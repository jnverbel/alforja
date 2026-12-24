<div dir="rtl">

<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · [हिन्दी](README.hi.md) · **العربية** · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja تطبيق لأجهزة Mac وWindows يضع ويكيبيديا والخرائط ومساعد ذكاء اصطناعي على قرص واحد، ويعمل دون إنترنت. لا يستخدم Docker ولا يثبّت شيئًا على الحاسوب، ويمكن حمله كاملًا على قرص خارجي.

## نسخة متفرعة من Project NOMAD

Alforja نسخة متفرعة (fork) من [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad)، الذي أنشأته شركة Crosstalk Solutions, LLC. الفكرة الأصلية ولوحة التحكم ومعظم الشيفرة من عملهم، والفضل يعود إليهم. هذه نسخة مستقلة: لا تصنعها Crosstalk Solutions ولا تدعمها ولا تتولى صيانتها. للتثبيت على Linux استخدم المشروع الأصلي.

## ما الذي فعلناه

- تطبيق أصلي لنظامي Mac وWindows من دون Docker: تنزيل ثم فك ضغط ثم فتح.
- يعمل من قرص خارجي، والتطبيق وبياناته معًا.
- لوحة التحكم بالإسبانية والإنجليزية. تستند الترجمة الإسبانية إلى عمل [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD).
- زر واحد ينزّل كل المحتوى على قرص خارجي: ويكيبيديا الإسبانية كاملة ونموذج ذكاء اصطناعي أقدر وخريطة مفصلة لكولومبيا. يحتاج إلى نحو 45 غيغابايت من المساحة الخالية.
- اسم وشعار وأيقونات جديدة.
- أزلنا حزم فيديوهات صنّاع المحتوى لأن ترخيصها لا يسمح بإعادة التوزيع، وأزلنا التثبيت على Linux باستخدام Docker.

## الاستخدام

يوجد ملف تنزيل لكل نظام، وكلاهما في [أحدث إصدار](https://github.com/jnverbel/alforja/releases/latest):

| النظام | التنزيل | يُفتح بواسطة | المتطلبات |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | شريحة Apple ونظام macOS 15 أو أحدث وقرص بتنسيق APFS |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | نظام Windows 10 أو 11 بمعمارية 64 بت وقرص بتنسيق NTFS |

1. نزّل الملف المناسب لنظامك وفك ضغطه بالكامل.
2. انقل `Alforja.app` (في Mac) أو المجلد `Alforja` (في Windows) إلى القرص الذي ستستخدمه.
3. افتحه من هناك. سينشئ بجانبه المجلد «Alforja Datos» وفيه كل المحتوى.

تطبيق Mac موقّع ومُتحقَّق منه من Apple. تطبيق Windows غير موقّع: في المرة الأولى اختر «مزيد من المعلومات» (More info) ثم «التشغيل على أي حال» (Run anyway).

لوحة التحكم متاحة بالإسبانية والإنجليزية. الأدلة المفصلة بالإسبانية: [Mac](../../mac/README.md) و[Windows](../../windows/README.md).

## الترخيص

منشور بموجب [ترخيص Apache 2.0](../../LICENSE)، وهو ترخيص المشروع الأصلي نفسه. [التغييرات](../../CAMBIOS.md) من عمل Inversiones Nupa SAS. يتضمن التطبيق برامج أخرى لها تراخيصها الخاصة: [Mac](../../mac/LICENCIAS.md) و[Windows](../../windows/LICENCIAS.md).

</div>
