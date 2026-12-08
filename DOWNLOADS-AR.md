<div dir="rtl">

# WordCraft 0.20.1 — إصلاح العلامة المائية العربية

هذه نسخة معدّلة من [storytold/wordcraft](https://github.com/storytold/wordcraft) تعالج مشكلة ظهور العلامة المائية العربية **حروفًا مقطّعة أو مربّعات فارغة (tofu)** على ويندوز وديبيان.

## تحميل مباشر (بدون تسجيل دخول)

| الملف | المنصّة | الحجم | الرابط |
|---|---|---|---|
| `wordcraft_0.20.1-1_amd64.deb` | ديبيان/أوبونتو | 64 MB (يشمل أداة `wordcraft-cli`) | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.1-1_amd64.deb) |
| `wordcraft_0.20.1-1_amd64_no-cli.deb` | ديبيان/أوبونتو | 41.7 MB (بلا `wordcraft-cli`) | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft_0.20.1-1_amd64_no-cli.deb) |
| `wordcraft-0.20.1-windows-x86_64.zip` | ويندوز 64-بت | 74 MB | [تحميل](https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/latest/download/wordcraft-0.20.1-windows-x86_64.zip) |

صفحة الإصدار: <https://github.com/abdulkarimMahmoud/wordcraft-watermark-fix/releases/tag/v0.20.1-arabic-watermark>

## التثبيت

**ديبيان / أوبونتو**

```bash
sudo apt install ./wordcraft_0.20.1-1_amd64.deb
# يُنصح بتثبيت خط عربي، وإلا ظهرت مربّعات فارغة بدل الحروف:
sudo apt install fonts-noto-core
```

**ويندوز**

1. فك ضغط الملف.
2. شغّل `wordcraft.exe` (لا يحتاج تثبيت).
3. إن ظهر SmartScreen: **More info → Run anyway**.

## ما الذي أُصلح؟

- `watermark_shape()` جديدة في `crates/layout/src/watermark.rs`:
  - تشكيل عربي صحيح (ربط الحروف + ترتيب بصري bidi)، بدل تمرير النص بترتيبه المنطقي.
  - اختيار وجه خط يحتوي المحارف فعليًا (fallback للرموز غير الموجودة في الخط الأساسي) بدل الاعتماد على `Aptos` الذي يعيد `glyph_id = 0` فتظهر مربّعات فارغة.
  - حساب العروض بمقياس `em` لكل قطعة مُشكَّلة، مع احترام `x_offset` / `y_offset`.
- إعادة كتابة `draw_watermark` ودالة `watermark()` في المُصدِّرات لتقديم القلم حسب الترتيب البصري (كان يتقدّم بالترتيب المنطقي ويتجاهل الإزاحات).
- بناء على GitHub Actions عبر `build-artifacts.yml`: وظيفة على `ubuntu-22.04` تُنتج حزمة `.deb`، ووظيفة على `windows-latest` تُنتج `wordcraft.exe`.

## التحقّق

- الملف التنفيذي داخل الـdeb شُغّل فعليًا وأنتج علامة مائية عربية متصلة: `proof_deb_binary.png`.
- بصمة `usr/bin/wordcraft` في حزمة `_no-cli` مطابقة تمامًا للنسخة المختبرة.
- تفاصيل التشخيص الكامل في `تقرير_العلامة_المائية.md` والرقعة في `arabic-watermark-fix.patch`.

</div>
