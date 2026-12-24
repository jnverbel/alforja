<img src="../../admin/public/alforja.svg" width="160" alt="Alforja" />

# Alforja

[Español](../../README.md) · [English](README.en.md) · [简体中文](README.zh.md) · **हिन्दी** · [العربية](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md) · [Deutsch](README.de.md) · [日本語](README.ja.md)

Alforja, Mac और Windows के लिए एक ऐप है जो विकिपीडिया, नक्शे और एक कृत्रिम बुद्धिमत्ता (AI) सहायक को एक ड्राइव पर रखता है और बिना इंटरनेट के चलता है। यह Docker का उपयोग नहीं करता, कंप्यूटर पर कुछ भी इंस्टॉल नहीं करता, और पूरा ऐप एक बाहरी ड्राइव पर साथ ले जाया जा सकता है।

## Project NOMAD का फ़ोर्क

Alforja, [Project NOMAD™](https://github.com/Crosstalk-Solutions/project-nomad) का एक फ़ोर्क है, जिसे Crosstalk Solutions, LLC ने बनाया है। मूल विचार, पैनल और अधिकांश कोड उन्हीं का है, और इसका श्रेय उन्हीं को जाता है। यह एक स्वतंत्र संस्करण है: Crosstalk Solutions इसे न बनाता है, न इसका समर्थन करता है और न ही इसका रखरखाव करता है। Linux पर इंस्टॉल करने के लिए मूल प्रोजेक्ट का उपयोग करें।

## हमने क्या किया

- Mac और Windows के लिए नेटिव ऐप, बिना Docker के: डाउनलोड करें, एक्सट्रैक्ट करें और खोलें।
- यह बाहरी ड्राइव से चलता है, ऐप और उसका डेटा एक साथ रहते हैं।
- पैनल स्पेनिश और अंग्रेज़ी में है। स्पेनिश अनुवाद [FuryNocturn](https://github.com/FuryNocturn/FNProject-NOMAD) के काम पर आधारित है।
- बाहरी ड्राइव पर एक बटन से सब कुछ डाउनलोड होता है: पूरा स्पेनिश विकिपीडिया, एक अधिक सक्षम AI मॉडल और कोलंबिया का विस्तृत नक्शा। इसके लिए लगभग 45 GB खाली जगह चाहिए।
- नया नाम, लोगो और आइकन।
- हमने क्रिएटर्स के वीडियो पैक हटा दिए, क्योंकि उनका लाइसेंस पुनर्वितरण की अनुमति नहीं देता, और Docker वाला Linux इंस्टॉलेशन भी हटा दिया।

## इसका उपयोग करें

हर सिस्टम के लिए एक डाउनलोड है, और दोनों [नवीनतम रिलीज़](https://github.com/jnverbel/alforja/releases/latest) में हैं:

| सिस्टम | डाउनलोड | इससे खोलें | आवश्यकताएँ |
|---|---|---|---|
| Mac | `Alforja-….zip` | `Alforja.app` | Apple चिप, macOS 15 या बाद का संस्करण और APFS ड्राइव |
| Windows | `Alforja-Windows-….zip` | `Alforja\Alforja.exe` | 64-बिट Windows 10 या 11 और NTFS ड्राइव |

1. अपने सिस्टम की फ़ाइल डाउनलोड करें और उसे पूरी तरह एक्सट्रैक्ट करें।
2. `Alforja.app` (Mac) या `Alforja` फ़ोल्डर (Windows) को उस ड्राइव पर ले जाएँ जहाँ उसका उपयोग करना है।
3. उसे वहीं से खोलें। वह अपने पास “Alforja Datos” फ़ोल्डर बनाता है, जिसमें सारी सामग्री रहती है।

Mac ऐप Apple द्वारा हस्ताक्षरित और सत्यापित है। Windows ऐप पर हस्ताक्षर नहीं है: पहली बार “अधिक जानकारी” (More info) और फिर “फिर भी चलाएँ” (Run anyway) चुनें।

पैनल स्पेनिश और अंग्रेज़ी में उपलब्ध है। विस्तृत गाइड स्पेनिश में हैं: [Mac](../../mac/README.md) और [Windows](../../windows/README.md)।

## लाइसेंस

मूल प्रोजेक्ट की तरह ही [Apache 2.0 लाइसेंस](../../LICENSE) के तहत प्रकाशित। [बदलाव](../../CAMBIOS.md) Inversiones Nupa SAS के हैं। ऐप में अन्य प्रोग्राम शामिल हैं जिनके अपने लाइसेंस हैं: [Mac](../../mac/LICENCIAS.md) और [Windows](../../windows/LICENCIAS.md)।
