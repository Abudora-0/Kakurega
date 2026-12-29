<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi अपने अलग Windows ऐप में, फ़ोन के साथ sync, और ब्राउज़र history में कुछ नहीं।</p>

<p align="center">
  <a href="https://kakurega-nu.vercel.app">kakurega-nu.vercel.app</a>
</p>

<p align="center">
  <a href="https://github.com/Abudora-0/Kakurega/releases/latest"><img src="https://img.shields.io/github/v/release/Abudora-0/Kakurega?color=b5321f" alt="Latest release"></a>
  <a href="https://github.com/Abudora-0/Kakurega/releases"><img src="https://img.shields.io/github/downloads/Abudora-0/Kakurega/total?color=1c1b19" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1c1b19" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/built%20with-Tauri%202-1c1b19" alt="Built with Tauri 2">
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Strict-b5321f" alt="PolyForm Strict license"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português</a> | हिन्दी | <a href="README.ur.md">اردو</a>
</p>

Kakurega (隠れ家, मतलब "छिपने की जगह") manga server [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) और उसके sync server [SyncYomi](https://github.com/SyncYomi/SyncYomi) का desktop ऐप है। एक ऐप खोलिए और पढ़िए। दोनों server यह खुद चालू करता है और window बंद करने पर बंद कर देता है।

![लाइब्रेरी](../docs/screenshots/library.png)

## यह क्या करता है

- पहली बार खोलने पर Suwayomi और SyncYomi डाउनलोड करता है और उन्हें update रखता है। Java या कुछ और पहले से install करने की ज़रूरत नहीं।
- अलग-अलग profile रखता है, हर एक की अपनी library, extensions और sync key। एक फ़ोन के Komikku के साथ और दूसरा TachiyomiSY के साथ चल सकता है।
- खोलते और बंद करते समय sync करता है। अगर फ़ोन ने हाल में sync नहीं किया, तो ऊपर एक पंक्ति Sync now दबाने को कहती है।
- आपने जहाँ छोड़ा था वह दिखाता है, साथ में Continue reading बटन।
- पुराने, बंद हो चुके और गायब extensions दिखाता है, आपके sources जाँचता है, और source खत्म होने पर series को दूसरी जगह ले जाने में मदद करता है।
- दिन (Paper) और रात (Ink) दोनों रूप हैं।
- Alt+Q से window छिपती और वापस आती है। PIN और नए chapter की सूचना भी चालू कर सकते हैं।

Windows चालू होने पर कुछ नहीं चलता।

| रात वाला रूप | Profiles |
| --- | --- |
| ![रात वाला रूप](../docs/screenshots/night.png) | ![Profiles](../docs/screenshots/profiles.png) |

तस्वीरों में series के नाम असली हैं। Cover art इन्हीं तस्वीरों के लिए बनाया गया है, असली covers नहीं हैं।

## Install

1. [नए release](https://github.com/Abudora-0/Kakurega/releases/latest) से `Kakurega-setup.exe` डाउनलोड करें।
2. उसे चलाएँ। Installer पर code signature नहीं है, इसलिए Windows SmartScreen रोक सकता है। "More info" फिर "Run anyway" चुनें।
3. Kakurega खोलें। पहली बार लगभग 350 MB डाउनलोड होता है।

अगर इस PC पर आप पहले से Suwayomi चलाते हैं, तो Kakurega उसकी सामान्य data folder वाली library खोलता है। पुराना Suwayomi पहले बंद करें, क्योंकि दो प्रोग्राम एक library साथ नहीं चला सकते। Suwayomi update करने से पहले हर profile का database backup folder में कॉपी होता है। यह Suwayomi में Washi theme जोड़कर उसे चुनता भी है। Suwayomi की Appearance settings में इसे बदल सकते हैं।

Windows पूछ सकता है कि SyncYomi को firewall से गुज़रने दें या नहीं। Private network पर अनुमति दें, वरना फ़ोन जुड़ नहीं पाएगा।

## फ़ोन जोड़ें

1. Kakurega में Phone खोलें, फिर Open SyncYomi here। SyncYomi account और API key बनाएँ।
2. Reader पर लौटें, key को Sync key में paste करके save करें।
3. Komikku या TachiyomiSY में Data and storage खोलें, SyncYomi चुनें, और Phone panel वाला address और वही key डालें।
4. Sync now दबाएँ।

फ़ोन और PC एक ही Wi-Fi पर हों और Kakurega खुला हो। PC फ़ोन से ज़बरदस्ती sync नहीं करा सकता, इसलिए बटन दबाने से बचना हो तो फ़ोन ऐप में automatic sync चालू करें।

## Sources और extensions

Kakurega में कोई manga या extension नहीं आता। वे आप Suwayomi में खुद जोड़ते हैं। Sources panel extensions को update और reinstall कर सकता है, पर जो site रोकती है या बंद हो चुकी है उसे ठीक नहीं कर सकता। ऐसी series दूसरे source पर ले जाएँ।

## Source से build करें

Node, pnpm, Rust और Visual Studio C++ build tools चाहिए।

```sh
pnpm install
pnpm dev
pnpm build
```

Installer `src-tauri/target/release/bundle/nsis/` में बनता है। अलग settings के साथ चलाने के लिए `KAKUREGA_HOME` में कोई folder दें।

## श्रेय और license

Kakurega एक स्वतंत्र project है, Suwayomi, SyncYomi, Komikku या TachiyomiSY से इसका संबंध नहीं। Suwayomi और SyncYomi उनके अपने release से डाउनलोड होते हैं। `ui/fonts` के fonts Shippori Mincho और Zen Kaku Gothic New हैं (SIL Open Font License)। किसी भी गैर-व्यावसायिक काम के लिए Kakurega मुफ़्त है। आप इसे बेच नहीं सकते, इससे पैसे नहीं कमा सकते, इसकी कॉपियाँ नहीं बाँट सकते, और इसके code पर अपना ऐप नहीं बना सकते। Source इसलिए public है कि आप देख सकें यह क्या करता है, पर यह open source नहीं है। पूरी शर्तें [LICENSE](../LICENSE) (PolyForm Strict 1.0.0) में हैं।
