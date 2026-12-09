<div dir="rtl">

# WordCraft 0.20.3 — واجهة عربية + إصلاح العلامة المائية العربية

نسخة معدّلة من [storytold/wordcraft](https://github.com/storytold/wordcraft) تعالج ثلاث مشكلات:

1. العلامة المائية العربية كانت تُرسم **حروفًا مقطّعة أو مربّعات فارغة (tofu)** على ويندوز وديبيان.
2. الواجهة كانت **إنجليزية فقط**، لأن حِزم الترجمة (`craft-i18n`) لم تكن مُدمجة في البناء.
3. مربّع **«Update available»** كان يظهر في كل تشغيل ويعرض استبدال هذه النسخة بإصدار المطوّر الأصلي.

## تحميل مباشر (بدون تسجيل دخول)

| الملف | المنصّة | الحجم | الرابط |
|---|---|---|---|
| `wordcraft-0.20.3-all-platforms.zip` | **حزمة واحدة: deb + msi + exe** | 208 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.3-all-platforms.zip) |
| `wordcraft_0.20.3-1_amd64.deb` | ديبيان/أوبونتو (مع `wordcraft-cli`) | 63.2 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.3-1_amd64.deb) |
| `wordcraft_0.20.3-1_amd64_no-cli.deb` | ديبيان/أوبونتو (أخف، بلا CLI) | 41.7 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.3-1_amd64_no-cli.deb) |
| `wordcraft-0.20.3-windows-x64.msi` | ويندوز 64-بت — مثبّت MSI | 74.1 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.3-windows-x64.msi) |
| `wordcraft-0.20.3-windows-x64.exe` | ويندوز 64-بت — exe مباشر | 204 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.3-windows-x64.exe) |
| `wordcraft-0.20.3-windows-x86_64-ar.zip` | ويندوز — حزمة محمولة (exe + cli + README) | 74 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.3-windows-x86_64-ar.zip) |

صفحة الإصدار: <https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/tag/v0.20.3-arabic-ui>

النسخة السابقة (0.20.1-2) ما زالت متاحة في الإصدار <https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/tag/v0.20.1-arabic-watermark>.

## التثبيت

**ديبيان / أوبونتو**

```bash
sudo apt install ./wordcraft_0.20.3-1_amd64.deb
# لا بد من خط عربي، وإلا ظهرت مربّعات فارغة بدل الحروف:
sudo apt install fonts-noto-core
```

**مثبّت MSI (ويندوز)**

1. شغّل `wordcraft-0.20.3-windows-x64.msi` (نقرة مزدوجة).
2. المثبّت ثنائي النطاق: **«أنت فقط»** (بلا صلاحيات مدير، إلى `%LOCALAPPDATA%\Programs\ArtCraft\WordCraft`) أو **«كل مستخدمي الجهاز»** (إلى `Program Files\ArtCraft\WordCraft`).
3. يُسجّل ارتباطات الملفات و«فتح باستخدام» في Explorer، ويضيف اختصارًا في قائمة ابدأ، وخيار «Launch WordCraft» بعد التثبيت.
4. للتثبيت الصامت: `msiexec /i wordcraft-0.20.3-windows-x64.msi /qn`.

**النسخة المحمولة (ZIP / exe)**

فك الضغط ← شغّل `wordcraft.exe` (لا يحتاج تثبيت). إن ظهر SmartScreen: **More info → Run anyway**.

## كيف تظهر الواجهة بالعربية؟

- الإعداد `language` قيمته الافتراضية `auto`: الواجهة تتبع لغة النظام (لغة عرض ويندوز، أو `LANG`/`LC_*` على لينكس).
- للتبديل يدويًا: **ملف ▸ الخيارات ▸ لغة الواجهة** ← «العربية».
- العربية هي اللغة الوحيدة في [`RTL_LANGUAGES`](crates/ui-egui/src/i18n.rs)، فتُقلَب الواجهة كاملة إلى اتجاه يمين-إلى-يسار عبر `crates/ui-egui/src/rtl.rs`.

## ما الذي أُصلح؟

- **0.20.3 — لا تنبيه تحديث:** كان `apps/wordcraft/src/main.rs` يستدعي `set_startup_update_check(true)`، فيفحص عند كل تشغيل إصدارات المستودع الأصلي `storytold/wordcraft` ويقترح استبدال نسختنا بـ0.20.2. صار الاستدعاء `false`: لا مربّع عند الإقلاع، ويبقى **Help ▸ Check for Updates** اليدوي.
- **0.20.3 — رفع الإصدار:** `Cargo.toml` و`Cargo.lock` (19 حزمة داخلية) إلى `0.20.3`، فترقّي `apt` و`msiexec` فوق 0.20.1/0.20.2 مباشرة.
- **الواجهة العربية:** `crates/ui-egui/build.rs` يقرأ `CRAFT_I18N_DIR`، وإن غاب يُبنى البرنامج **إنجليزيًا فقط**. أُضيفت خطوة في `build-artifacts.yml` تستنسخ [storytold/craft-i18n](https://github.com/storytold/craft-i18n) عند الـSHA المثبّت في `craft-i18n.rev` (`217f4130`) وتضبط `CRAFT_I18N_DIR` + `CRAFT_I18N_REQUIRED=1`. حزمة `ar` فيها **2864** مدخلاً في `wordcraft.tsv` و**497** في `common.tsv`.
- **العلامة المائية:** `watermark_shape()` في `crates/layout/src/watermark.rs` (تشكيل عربي + ترتيب بصري bidi + fallback لوجه خط يحتوي المحارف + عروض بمقياس `em`)، وإعادة كتابة `draw_watermark` و`watermark()` في المُصدِّرات لتقديم القلم حسب الترتيب البصري مع احترام `x_offset`/`y_offset`.

## التحقّق

- واجهة عربية كاملة باتجاه RTL من الحزمة نفسها، وبلا مربّع تحديث: `proof_arabic_ui.png`.
- علامة مائية عربية متصلة في PDF عبر `wordcraft-cli`: `proof_arabic_watermark_new.png`.
- `wordcraft --version` → `wordcraft 0.20.3`، و`msiinfo` → `ProductVersion 0.20.3`.
- تفاصيل التشخيص الكامل في `تقرير_العلامة_المائية.md` والرقعة في `arabic-watermark-fix.patch`.

## ملاحظة عن التغطية

بقيت نصوص إنجليزية قليلة: أسماء القوالب المضمّنة (بيانات مستند لا واجهة)، وبعض تسميات أدوات مثل `Paragraph Tools`، وسطور حوارات إطار العمل التي لا مدخل لها في `common.tsv` العربي. أي سطر غير مترجم يظهر بالإنجليزية تلقائيًا، والتغطية تزيد سطرًا بسطر في `craft-i18n`.

</div>
