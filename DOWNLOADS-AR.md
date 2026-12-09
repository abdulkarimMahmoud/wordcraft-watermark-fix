<div dir="rtl">

# WordCraft 0.20.1 — واجهة عربية + إصلاح العلامة المائية العربية

نسخة معدّلة من [storytold/wordcraft](https://github.com/storytold/wordcraft) تعالج مشكلتين:

1. العلامة المائية العربية كانت تُرسم **حروفًا مقطّعة أو مربّعات فارغة (tofu)** على ويندوز وديبيان.
2. الواجهة كانت **إنجليزية فقط**، لأن حِزم الترجمة (`craft-i18n`) لم تكن مُدمجة في البناء.

## تحميل مباشر (بدون تسجيل دخول)

### النسخة المعرَّبة (واجهة عربية + RTL)

| الملف | المنصّة | الحجم | الرابط |
|---|---|---|---|
| `wordcraft_0.20.1-2_amd64.deb` | ديبيان/أوبونتو (مع `wordcraft-cli`) | 66 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.1-2_amd64.deb) |
| `wordcraft_0.20.1-2_amd64_no-cli.deb` | ديبيان/أوبونتو (بلا CLI، أخف) | 43.7 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.1-2_amd64_no-cli.deb) |
| `wordcraft-0.20.1-windows-x64.msi` | ويندوز 64-بت — **مثبّت MSI** | 77.7 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-windows-x64.msi) |
| `wordcraft-0.20.1-windows-x64.exe` | ويندوز 64-بت — **ملف exe مباشر (بلا تثبيت)** | 214 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-windows-x64.exe) |
| `wordcraft-0.20.1-windows-x86_64-ar.zip` | ويندوز 64-بت — نسخة محمولة (ZIP) | 77.5 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-windows-x86_64-ar.zip) |

| `wordcraft-0.20.1-all-platforms.zip` | **حزمة واحدة: deb + msi + exe** | 208 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-all-platforms.zip) |

### النسخة السابقة (واجهة إنجليزية، العلامة المائية مُصلحة)

| الملف | الحجم | الرابط |
|---|---|---|
| `wordcraft_0.20.1-1_amd64.deb` | 64 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.1-1_amd64.deb) |
| `wordcraft-0.20.1-windows-x86_64.zip` | 74 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-windows-x86_64.zip) |

صفحة الإصدار: <https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/tag/v0.20.1-arabic-watermark>

## التثبيت

**ديبيان / أوبونتو**

```bash
sudo apt install ./wordcraft_0.20.1-2_amd64.deb
# لا بد من خط عربي، وإلا ظهرت مربّعات فارغة بدل الحروف:
sudo apt install fonts-noto-core
```

**ويندوز**

1. فك ضغط الملف.
2. شغّل `wordcraft.exe` (لا يحتاج تثبيت).
3. إن ظهر SmartScreen: **More info → Run anyway**.

**مثبّت MSI (ويندوز)**

1. شغّل `wordcraft-0.20.1-windows-x64.msi` (نقرة مزدوجة).
2. المثبّت ثنائي النطاق: **«أنت فقط»** (بلا صلاحيات مدير، إلى `%LOCALAPPDATA%\Programs\ArtCraft\WordCraft`) أو **«كل مستخدمي الجهاز»** (إلى `Program Files\ArtCraft\WordCraft`).
3. يُسجّل ارتباطات الملفات و«فتح باستخدام» في Explorer، ويضيف اختصارًا في قائمة ابدأ، ويوفّر خيار «Launch WordCraft» بعد التثبيت.
4. للتثبيت الصامت: `msiexec /i wordcraft-0.20.1-windows-x64.msi /qn`.

## كيف تظهر الواجهة بالعربية؟

- الإعداد `language` قيمته الافتراضية `auto`: الواجهة تتبع لغة النظام (لغة عرض ويندوز، أو `LANG`/`LC_*` على لينكس).
- للتبديل يدويًا: **ملف ▸ الخيارات ▸ لغة الواجهة** ← «العربية».
- العربية هي اللغة الوحيدة في [`RTL_LANGUAGES`](crates/ui-egui/src/i18n.rs) حاليًا، فتُقلَب الواجهة كاملة (الشريط، الأجزاء، الأشرطة الجانبية) إلى اتجاه يمين-إلى-يسار عبر `crates/ui-egui/src/rtl.rs`.

## ما الذي أُصلح؟

- **البناء (هذه الجولة):** كان `crates/ui-egui/build.rs` يقرأ متغيّر `CRAFT_I18N_DIR`، وإن لم يكن مضبوطًا يُبنى البرنامج **إنجليزيًا فقط** بصمت. أُضيفت خطوة في `build-artifacts.yml` تستنسخ [storytold/craft-i18n](https://github.com/storytold/craft-i18n) عند الـSHA المثبّت في `craft-i18n.rev` (`217f4130`) وتضبط `CRAFT_I18N_DIR` + `CRAFT_I18N_REQUIRED=1`؛ فترفض البناء إن غابت الترجمة. حزمة `ar` فيها **2864** مدخلاً في `wordcraft.tsv` و**497** في `common.tsv`.
- **رفع إصدار الحزمة:** `make_deb.sh` صار يقبل `REV`، فبُنيت الحزمة كـ`0.20.1-2` كي يرقّيها `apt` فوق `0.20.1-1`.
- **العلامة المائية:** `watermark_shape()` في `crates/layout/src/watermark.rs` (تشكيل عربي + ترتيب بصري bidi + fallback لوجه خط يحتوي المحارف + عروض بمقياس `em`)، وإعادة كتابة `draw_watermark` و`watermark()` في المُصدِّرات لتقديم القلم حسب الترتيب البصري مع احترام `x_offset`/`y_offset`.

## التحقّق

- واجهة عربية كاملة باتجاه RTL من الحزمة نفسها: `proof_arabic_ui.png` (لقطة تحت Xvfb).
- علامة مائية عربية متصلة في PDF عبر `wordcraft-cli`: `proof_arabic_watermark_new.png`.
- تفاصيل التشخيص الكامل في `تقرير_العلامة_المائية.md` والرقعة في `arabic-watermark-fix.patch`.

## ملاحظة عن التغطية

ما زالت بعض النصوص إنجليزية: رسائل مربّع «Update available» (تأتي من إطار العمل `craft` لا من كتالوج التطبيق)، وأسماء القوالب المضمّنة (بيانات مستند لا واجهة)، وبعض تسميات أدوات مثل `Paragraph Tools`. أي سطر غير مترجم يظهر بالإنجليزية تلقائيًا، والتغطية تزيد سطرًا بسطر في `craft-i18n`.

</div>
