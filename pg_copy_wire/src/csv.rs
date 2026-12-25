//! CSV record decoding helpers for [`TextCopyDecoder`].

use std::borrow::Cow;

use crate::{
  error::{Error, Result},
  text::{CopyField, TextCopyDecoder, TextRowBuf},
};

impl TextCopyDecoder {
  pub(crate) fn decode_csv_record<'a>(
    &self,
    line: &'a [u8],
    out_field_li: &mut Vec<CopyField<'a>>,
  ) -> Result<()> {
    let delimiter = self.delimiter;
    let quote = self.quote;
    let escape = self.escape;
    let mut pos = 0_usize;
    let mut col_idx = 0_usize;
    loop {
      let mut field_start = pos;
      let mut is_empty = true;
      let mut was_quoted = false;
      let mut quoted = false;
      let mut after_quote = false;
      let mut quote_inner_end = pos;
      let mut unescaped: Option<Vec<u8>> = None;
      let mut hit_delim = false;
      loop {
        let Some(&byte) = line.get(pos) else {
          if quoted {
            out_field_li.clear();
            return Err(Error::UnterminatedQuote);
          }
          break;
        };
        pos = pos.saturating_add(1);
        if quoted {
          if byte == escape && escape != quote {
            match line.get(pos).copied() {
              Some(next) if next == quote || next == escape => {
                let buf = unescaped.get_or_insert_with(|| line[field_start..pos - 1].to_vec());
                pos = pos.saturating_add(1);
                buf.push(next);
              }
              _ => {
                if let Some(buf) = unescaped.as_mut() {
                  buf.push(byte);
                }
              }
            }
          } else if byte == quote {
            if escape == quote && line.get(pos) == Some(&quote) {
              let buf = unescaped.get_or_insert_with(|| line[field_start..pos - 1].to_vec());
              pos = pos.saturating_add(1);
              buf.push(quote);
            } else {
              quoted = false;
              after_quote = true;
              quote_inner_end = pos - 1;
            }
          } else if let Some(buf) = unescaped.as_mut() {
            buf.push(byte);
          }
          continue;
        }
        if after_quote {
          if byte == delimiter {
            hit_delim = true;
            break;
          }
          if byte == b'\r' {
            continue;
          }
          out_field_li.clear();
          return Err(Error::DataAfterClosingQuote);
        }
        if byte == quote && is_empty && !was_quoted {
          quoted = true;
          was_quoted = true;
          field_start = pos;
          continue;
        }
        if byte == delimiter {
          quote_inner_end = pos - 1;
          hit_delim = true;
          break;
        }
        if byte == b'\r' {
          if is_empty {
            field_start = pos;
          } else if unescaped.is_none() {
            unescaped = Some(line[field_start..pos - 1].to_vec());
          }
          continue;
        }
        is_empty = false;
        if let Some(buf) = unescaped.as_mut() {
          buf.push(byte);
        }
      }
      if !hit_delim && !was_quoted {
        quote_inner_end = pos;
      }
      let raw_slice = &line[field_start..quote_inner_end];
      let field_bytes = unescaped.as_deref().unwrap_or(raw_slice);
      if self.is_csv_null(field_bytes, was_quoted, col_idx) {
        out_field_li.push(None);
      } else if let Some(buf) = unescaped {
        out_field_li.push(Some(Cow::Owned(buf)));
      } else {
        out_field_li.push(Some(Cow::Borrowed(raw_slice)));
      }
      if !hit_delim {
        break;
      }
      col_idx = col_idx.saturating_add(1);
    }
    Ok(())
  }

  pub(crate) fn decode_csv_into_buf(&self, line: &[u8], out: &mut TextRowBuf) -> Result<()> {
    let delimiter = self.delimiter;
    let quote = self.quote;
    let escape = self.escape;
    let mut pos = 0_usize;
    let mut col_idx = 0_usize;
    loop {
      let data_start = out.data.len();
      let mut is_empty = true;
      let mut was_quoted = false;
      let mut quoted = false;
      let mut after_quote = false;
      let mut hit_delim = false;
      loop {
        let Some(&byte) = line.get(pos) else {
          if quoted {
            out.clear();
            return Err(Error::UnterminatedQuote);
          }
          break;
        };
        pos = pos.saturating_add(1);
        if quoted {
          if byte == escape && escape != quote {
            match line.get(pos).copied() {
              Some(next) if next == quote || next == escape => {
                pos = pos.saturating_add(1);
                out.data.push(next);
              }
              _ => out.data.push(byte),
            }
          } else if byte == quote {
            if escape == quote && line.get(pos) == Some(&quote) {
              pos = pos.saturating_add(1);
              out.data.push(quote);
            } else {
              quoted = false;
              after_quote = true;
            }
          } else {
            out.data.push(byte);
          }
          continue;
        }
        if after_quote {
          if byte == delimiter {
            hit_delim = true;
            break;
          }
          if byte == b'\r' {
            continue;
          }
          out.clear();
          return Err(Error::DataAfterClosingQuote);
        }
        if byte == quote && is_empty && !was_quoted {
          quoted = true;
          was_quoted = true;
          continue;
        }
        if byte == delimiter {
          hit_delim = true;
          break;
        }
        if byte == b'\r' {
          continue;
        }
        is_empty = false;
        out.data.push(byte);
      }
      let field_bytes = &out.data[data_start..];
      if self.is_csv_null(field_bytes, was_quoted, col_idx) {
        out.data.truncate(data_start);
        out.span_li.push(None);
      } else {
        out.span_li.push(Some((data_start, out.data.len())));
      }
      if !hit_delim {
        break;
      }
      col_idx = col_idx.saturating_add(1);
    }
    Ok(())
  }

  fn is_csv_null(&self, field: &[u8], was_quoted: bool, col_idx: usize) -> bool {
    let is_null_token = field == self.null_bytes.as_slice();
    let force_null = matches!(self.force_null_flag_li.get(col_idx), Some(&true));
    let force_not_null = matches!(self.force_not_null_flag_li.get(col_idx), Some(&true));
    if was_quoted {
      is_null_token && force_null
    } else {
      is_null_token && !force_not_null
    }
  }
}
