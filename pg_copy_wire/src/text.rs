//! Streaming PostgreSQL text and CSV `COPY` decoder and encoder.

use std::borrow::Cow;

use record_boundary::Scanner;

use crate::error::Result;

/// Decoded field from a text or CSV `COPY` record.
///
/// `None` represents SQL `NULL`. Plain unescaped fields borrow directly from
/// the input buffer (`Cow::Borrowed`), while fields requiring unescaping use
/// `Cow::Owned`.
pub type CopyField<'a> = Option<Cow<'a, [u8]>>;

/// Format configuration for text and CSV `COPY` encoding and decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextCopyOpt<'a> {
  /// `true` for CSV mode, `false` for PostgreSQL text mode.
  pub csv: bool,
  /// Column delimiter byte.
  pub delimiter: u8,
  /// Unquoted/unescaped `NULL` token bytes.
  pub null_bytes: &'a [u8],
  /// CSV quote byte (ignored in text mode).
  pub quote: u8,
  /// CSV escape byte (ignored in text mode, which always uses `b'\\'`).
  pub escape: u8,
  /// Whether to skip the first framed record as a header line.
  pub header: bool,
}

impl Default for TextCopyOpt<'_> {
  fn default() -> Self {
    Self::text()
  }
}

impl TextCopyOpt<'_> {
  /// Returns the default PostgreSQL text `COPY` options (`\t` delimiter, `\N` null).
  #[must_use]
  pub const fn text() -> Self {
    Self {
      csv: false,
      delimiter: b'\t',
      null_bytes: br"\N",
      quote: b'"',
      escape: b'\\',
      header: false,
    }
  }

  /// Returns the default PostgreSQL CSV `COPY` options (`,` delimiter, empty null, `"` quote/escape).
  #[must_use]
  pub const fn csv() -> Self {
    Self {
      csv: true,
      delimiter: b',',
      null_bytes: b"",
      quote: b'"',
      escape: b'"',
      header: false,
    }
  }
}

/// Reusable row buffer for allocation-free text and CSV record decoding.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextRowBuf {
  pub(crate) data: Vec<u8>,
  pub(crate) span_li: Vec<Option<(usize, usize)>>,
}

impl TextRowBuf {
  /// Creates an empty reusable row buffer.
  #[must_use]
  pub const fn new() -> Self {
    Self {
      data: Vec::new(),
      span_li: Vec::new(),
    }
  }

  /// Clears all decoded fields while retaining allocated capacity.
  pub fn clear(&mut self) {
    self.data.clear();
    self.span_li.clear();
  }

  /// Returns the number of fields in the decoded row.
  #[must_use]
  pub const fn len(&self) -> usize {
    self.span_li.len()
  }

  /// Returns `true` when the row holds zero fields.
  #[must_use]
  pub const fn is_empty(&self) -> bool {
    self.span_li.is_empty()
  }

  /// Returns the decoded bytes of column `idx`, or `None` for SQL `NULL` or out-of-bounds.
  #[must_use]
  pub fn field(&self, idx: usize) -> Option<&[u8]> {
    let (start, end) = (*self.span_li.get(idx)?)?;
    self.data.get(start..end)
  }

  /// Iterates over decoded fields in column order (`None` for SQL `NULL`).
  pub fn iter(&self) -> impl Iterator<Item = Option<&[u8]>> {
    self
      .span_li
      .iter()
      .map(|span| span.and_then(|(start, end)| self.data.get(start..end)))
  }
}

/// Incremental text and CSV `COPY` decoder backed by [`record_boundary::Scanner`].
#[derive(Debug, Clone)]
pub struct TextCopyDecoder {
  csv: bool,
  pub(crate) delimiter: u8,
  pub(crate) null_bytes: Vec<u8>,
  pub(crate) quote: u8,
  pub(crate) escape: u8,
  header: bool,
  pub(crate) force_null_flag_li: Vec<bool>,
  pub(crate) force_not_null_flag_li: Vec<bool>,
  scanner: Scanner,
  pos: usize,
  scan_pos: usize,
  header_done: bool,
  ended: bool,
}

impl TextCopyDecoder {
  /// Creates a streaming text or CSV decoder for `opt`.
  #[must_use]
  pub fn new(opt: TextCopyOpt<'_>) -> Self {
    let scanner = if opt.csv {
      Scanner::csv(opt.delimiter, opt.quote, opt.escape)
    } else {
      Scanner::text(b'\\')
    };
    Self {
      csv: opt.csv,
      delimiter: opt.delimiter,
      null_bytes: opt.null_bytes.to_vec(),
      quote: opt.quote,
      escape: opt.escape,
      header: opt.header,
      force_null_flag_li: Vec::new(),
      force_not_null_flag_li: Vec::new(),
      scanner,
      pos: 0,
      scan_pos: 0,
      header_done: false,
      ended: false,
    }
  }

  /// Marks zero-based column indices where quoted `NULL` strings still decode as `NULL` in CSV.
  #[must_use]
  pub fn with_force_null(mut self, col_idx_li: &[u32]) -> Self {
    self.force_null_flag_li = build_flag_li(col_idx_li);
    self
  }

  /// Marks zero-based column indices where unquoted `NULL` strings decode as literal text in CSV.
  #[must_use]
  pub fn with_force_not_null(mut self, col_idx_li: &[u32]) -> Self {
    self.force_not_null_flag_li = build_flag_li(col_idx_li);
    self
  }

  /// Returns a borrowed view of the active format options.
  #[must_use]
  pub fn opt(&self) -> TextCopyOpt<'_> {
    TextCopyOpt {
      csv: self.csv,
      delimiter: self.delimiter,
      null_bytes: &self.null_bytes,
      quote: self.quote,
      escape: self.escape,
      header: self.header,
    }
  }

  /// Returns `true` after a standalone `\.` end-of-data marker has been encountered.
  #[must_use]
  pub const fn ended(&self) -> bool {
    self.ended
  }

  /// Returns the number of consumed bytes from the start of the caller's buffer.
  #[must_use]
  pub const fn consumed(&self) -> usize {
    self.pos
  }

  /// Resets both the record start and incremental scan cursor after manual buffer compaction.
  ///
  /// The caller must subtract `consumed()` from `buf` before calling this, and must not
  /// drop unconsumed bytes already scanned ahead of `consumed()`.
  pub fn reset_cursor(&mut self, drained: usize) {
    self.pos = self.pos.saturating_sub(drained);
    self.scan_pos = self.scan_pos.saturating_sub(drained);
  }

  /// Drains all consumed bytes from `buf` and shifts internal scan offsets accordingly.
  ///
  /// Returns the number of drained bytes.
  pub fn drain_consumed(&mut self, buf: &mut Vec<u8>) -> usize {
    let drained = self.pos.min(buf.len());
    if drained > 0 {
      buf.drain(..drained);
      self.pos -= drained;
      self.scan_pos -= drained;
    }
    drained
  }

  /// Decodes the next complete `\n`-terminated record into `out_field_li`.
  ///
  /// Plain fields borrow from `buf`; escaped or CR-normalized fields use owned vectors.
  /// Returns `Ok(false)` when no complete record is available yet or after `\.` ends the stream.
  pub fn next_record_into<'a>(
    &mut self,
    buf: &'a [u8],
    out_field_li: &mut Vec<CopyField<'a>>,
  ) -> Result<bool> {
    self.step_into(buf, false, out_field_li)
  }

  /// Decodes the next record at end-of-stream, accepting a final record without trailing `\n`.
  pub fn next_record_final_into<'a>(
    &mut self,
    buf: &'a [u8],
    out_field_li: &mut Vec<CopyField<'a>>,
  ) -> Result<bool> {
    self.step_into(buf, true, out_field_li)
  }

  /// Decodes the next complete `\n`-terminated record into `out`, reusing `out`'s buffers.
  pub fn next_record_buf_into(&mut self, buf: &[u8], out: &mut TextRowBuf) -> Result<bool> {
    self.step_buf_into(buf, false, out)
  }

  /// Decodes the next record at end-of-stream into `out`, reusing `out`'s buffers.
  pub fn next_record_final_buf_into(&mut self, buf: &[u8], out: &mut TextRowBuf) -> Result<bool> {
    self.step_buf_into(buf, true, out)
  }

  fn next_framed_body<'a>(&mut self, buf: &'a [u8], final_chunk: bool) -> Option<&'a [u8]> {
    if self.ended || self.pos >= buf.len() {
      return None;
    }
    let record_end = if self.scan_pos < buf.len() {
      if let Some(n) = self.scanner.feed(&buf[self.scan_pos..]) {
        let end = self.scan_pos.saturating_add(n);
        self.scan_pos = end;
        end
      } else {
        self.scan_pos = buf.len();
        if !final_chunk {
          return None;
        }
        self.scanner.reset();
        buf.len()
      }
    } else {
      if !final_chunk {
        return None;
      }
      self.scanner.reset();
      buf.len()
    };
    let record = &buf[self.pos..record_end];
    self.pos = record_end;
    let body = record.strip_suffix(b"\n").unwrap_or(record);
    if body == b"\\." || body == b"\\.\r" {
      self.ended = true;
      return None;
    }
    Some(body)
  }

  fn step_into<'a>(
    &mut self,
    buf: &'a [u8],
    final_chunk: bool,
    out_field_li: &mut Vec<CopyField<'a>>,
  ) -> Result<bool> {
    out_field_li.clear();
    loop {
      let Some(body) = self.next_framed_body(buf, final_chunk) else {
        return Ok(false);
      };
      if self.header && !self.header_done {
        if self.csv {
          self.decode_csv_record(body, out_field_li)?;
          out_field_li.clear();
        }
        self.header_done = true;
        continue;
      }
      if self.csv {
        self.decode_csv_record(body, out_field_li)?;
      } else {
        self.decode_text_record(body, out_field_li);
      }
      return Ok(true);
    }
  }

  fn step_buf_into(&mut self, buf: &[u8], final_chunk: bool, out: &mut TextRowBuf) -> Result<bool> {
    out.clear();
    loop {
      let Some(body) = self.next_framed_body(buf, final_chunk) else {
        return Ok(false);
      };
      if self.header && !self.header_done {
        if self.csv {
          self.decode_csv_into_buf(body, out)?;
          out.clear();
        }
        self.header_done = true;
        continue;
      }
      if self.csv {
        self.decode_csv_into_buf(body, out)?;
      } else {
        self.decode_text_into_buf(body, out);
      }
      return Ok(true);
    }
  }

  fn decode_text_record<'a>(&self, line: &'a [u8], out_field_li: &mut Vec<CopyField<'a>>) {
    let mut pos = 0_usize;
    let delimiter = self.delimiter;
    let can_fast_null = !self.null_bytes.is_empty() && !self.null_bytes.contains(&delimiter);
    loop {
      let field_start = pos;
      if can_fast_null
        && let Some(rest) = line.get(pos..)
        && rest.starts_with(&self.null_bytes)
      {
        let after = pos.saturating_add(self.null_bytes.len());
        match line.get(after) {
          None => {
            out_field_li.push(None);
            break;
          }
          Some(&b) if b == delimiter => {
            out_field_li.push(None);
            pos = after.saturating_add(1);
            continue;
          }
          _ => {}
        }
      }
      let mut unescaped: Option<Vec<u8>> = None;
      let field_end;
      let hit_delim;
      loop {
        let Some(&byte) = line.get(pos) else {
          field_end = pos;
          hit_delim = false;
          break;
        };
        if byte == delimiter {
          field_end = pos;
          pos = pos.saturating_add(1);
          hit_delim = true;
          break;
        }
        if byte == b'\r' {
          if unescaped.is_none() {
            unescaped = Some(line[field_start..pos].to_vec());
          }
          pos = pos.saturating_add(1);
          continue;
        }
        if byte == b'\\' {
          let buf = unescaped.get_or_insert_with(|| line[field_start..pos].to_vec());
          pos = pos.saturating_add(1);
          pos = decode_text_escape(line, pos, buf);
          continue;
        }
        if let Some(buf) = unescaped.as_mut() {
          buf.push(byte);
        }
        pos = pos.saturating_add(1);
      }
      let raw_slice = &line[field_start..field_end];
      if text_raw_eq(raw_slice, &self.null_bytes) {
        out_field_li.push(None);
      } else if let Some(buf) = unescaped {
        out_field_li.push(Some(Cow::Owned(buf)));
      } else {
        out_field_li.push(Some(Cow::Borrowed(raw_slice)));
      }
      if !hit_delim {
        break;
      }
    }
  }

  fn decode_text_into_buf(&self, line: &[u8], out: &mut TextRowBuf) {
    let mut pos = 0_usize;
    let delimiter = self.delimiter;
    loop {
      let field_start = pos;
      let data_start = out.data.len();
      let field_end;
      let mut hit_delim = false;
      loop {
        let Some(&byte) = line.get(pos) else {
          field_end = pos;
          break;
        };
        if byte == delimiter {
          field_end = pos;
          pos = pos.saturating_add(1);
          hit_delim = true;
          break;
        }
        if byte == b'\r' {
          pos = pos.saturating_add(1);
          continue;
        }
        if byte == b'\\' {
          pos = pos.saturating_add(1);
          pos = decode_text_escape(line, pos, &mut out.data);
          continue;
        }
        out.data.push(byte);
        pos = pos.saturating_add(1);
      }
      let raw_slice = &line[field_start..field_end];
      if text_raw_eq(raw_slice, &self.null_bytes) {
        out.data.truncate(data_start);
        out.span_li.push(None);
      } else {
        out.span_li.push(Some((data_start, out.data.len())));
      }
      if !hit_delim {
        break;
      }
    }
  }
}

/// Decodes one backslash escape starting right after `b'\\'` and returns the new cursor.
fn decode_text_escape(line: &[u8], mut pos: usize, out: &mut Vec<u8>) -> usize {
  let Some(&next) = line.get(pos) else {
    out.push(b'\\');
    return pos;
  };
  pos = pos.saturating_add(1);
  match next {
    b'n' => out.push(b'\n'),
    b'r' => out.push(b'\r'),
    b't' => out.push(b'\t'),
    b'b' => out.push(8),
    b'f' => out.push(12),
    b'v' => out.push(11),
    b'\\' => out.push(b'\\'),
    b'x' => {
      let mut value = 0_u8;
      let mut digit_cnt = 0_usize;
      while digit_cnt < 2 {
        let Some(&raw) = line.get(pos) else {
          break;
        };
        let Some(digit) = pg_bytea::hex_digit(raw) else {
          break;
        };
        value = (value << 4) | digit;
        pos = pos.saturating_add(1);
        digit_cnt += 1;
      }
      out.push(if digit_cnt == 0 { b'x' } else { value });
    }
    first @ b'0'..=b'7' => {
      let mut value = first - b'0';
      let mut digit_cnt = 1_usize;
      while digit_cnt < 3 {
        let Some(&raw) = line.get(pos) else {
          break;
        };
        if !(b'0'..=b'7').contains(&raw) {
          break;
        }
        value = value.wrapping_mul(8).wrapping_add(raw - b'0');
        pos = pos.saturating_add(1);
        digit_cnt += 1;
      }
      out.push(value);
    }
    other => out.push(other),
  }
  pos
}

/// Compares a raw text field to `null_bytes`, ignoring unescaped `\r` bytes.
fn text_raw_eq(raw: &[u8], null_bytes: &[u8]) -> bool {
  if raw.len() == null_bytes.len() {
    return raw == null_bytes;
  }
  if raw.len() < null_bytes.len() || !raw.contains(&b'\r') {
    return false;
  }
  raw
    .iter()
    .copied()
    .filter(|&byte| byte != b'\r')
    .eq(null_bytes.iter().copied())
}

fn build_flag_li(col_idx_li: &[u32]) -> Vec<bool> {
  let max_idx = col_idx_li
    .iter()
    .filter_map(|&idx| usize::try_from(idx).ok())
    .max();
  let Some(max_idx) = max_idx else {
    return Vec::new();
  };
  let mut flag_li = vec![false; max_idx.saturating_add(1)];
  for &idx in col_idx_li {
    if let Ok(idx) = usize::try_from(idx)
      && let Some(slot) = flag_li.get_mut(idx)
    {
      *slot = true;
    }
  }
  flag_li
}
