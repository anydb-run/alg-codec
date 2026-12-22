התוצאות הממוצעות גאומטרית בהשוואה ל-`bitcode 0.6.9`, מבוססות על ארבעה סטי נתונים מתוך [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; קוד ה־benchmark רשום ב־[icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), על שתי פלטפורמות – Apple M2 Max ו־AMD EPYC: נפח הקידוד הגולמי ירד ב־33.2% (`zlib` ירד ב־13.4%, `zstd` ירד ב־9.2%), מהירות הפירוק מהקידוד עלתה פי 1.25, דחיסה שנייה ב־`zstd` עלתה פי 2.15; פירוט מלא לפי תרחיש רשום בסוף תחת "פירוט בדיקות הביצועים".

![השוואת מהירויות סידור, פירוק סידור ודחיסת zstd בין פלטפורמות](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![השוואת נפח הקידוד ונפח הדחיסה המשנית](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

יחס ההאצה הממוצע גאומטרית בשתי הפלטפורמות (`bitcode / icode`; ערך הגדול מ-`1.00x` מצביע על כך ש-`icode` מהיר יותר):

| פלטפורמה | סדרה | פירוק סדרה | פירוק בעזרת הפניות | דחיסת zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
