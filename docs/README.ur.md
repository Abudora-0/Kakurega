<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi اپنی الگ Windows ایپ میں، فون کے ساتھ sync، اور براؤزر history میں کچھ نہیں۔</p>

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
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português</a> | <a href="README.hi.md">हिन्दी</a> | اردو
</p>

<div dir="rtl">

Kakurega (隠れ家، یعنی "چھپنے کی جگہ") manga server [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) اور اس کے sync server [SyncYomi](https://github.com/SyncYomi/SyncYomi) کی desktop ایپ ہے۔ ایک ایپ کھولیں اور پڑھیں۔ دونوں server یہ خود چلاتی ہے اور window بند کرنے پر روک دیتی ہے۔

![لائبریری](../docs/screenshots/library.png)

## یہ کیا کرتی ہے

- پہلی بار کھولنے پر Suwayomi اور SyncYomi download کرتی ہے اور انہیں update رکھتی ہے۔ Java یا کچھ اور پہلے سے install کرنے کی ضرورت نہیں۔
- الگ الگ profiles رکھتی ہے، ہر ایک کی اپنی library، extensions اور sync key۔ ایک فون کے Komikku کے ساتھ اور دوسری TachiyomiSY کے ساتھ چل سکتی ہے۔
- کھولتے اور بند کرتے وقت sync کرتی ہے۔ اگر فون نے حال میں sync نہیں کیا تو اوپر ایک سطر Sync now دبانے کو کہتی ہے۔
- آپ نے جہاں چھوڑا تھا وہ دکھاتی ہے، ساتھ Continue reading کا button۔
- Komikku یا TachiyomiSY کی بیک اپ فائل سے پروفائل بھرتا ہے، اور سیریز کو ایک پروفائل سے دوسری میں منتقل کرتا ہے، پڑھنے کی جگہ وہی رہتی ہے۔
- تمام پروفائلز کا ایک فائل میں بیک اپ لیتا ہے اور اسی یا نئے PC پر واپس لاتا ہے۔
- ہر ہفتے پڑھے گئے چیپٹر گنتا ہے اور ادھوری چھوڑی ہوئی سیریز دکھاتا ہے۔
- پرانی، بند ہو چکی اور غائب extensions دکھاتی ہے، آپ کے sources جانچتی ہے، اور source ختم ہونے پر series کو دوسری جگہ لے جانے میں مدد دیتی ہے۔
- دن (Paper) اور رات (Ink) دونوں انداز موجود ہیں۔
- Alt+Q سے window چھپتی اور واپس آتی ہے۔ PIN اور نئے chapter کی اطلاع بھی لگا سکتے ہیں۔
- کسی پروفائل پر الگ PIN لگا سکتے ہیں یا اسے فہرست سے چھپا سکتے ہیں۔
- بھیس بدل سکتا ہے: ونڈو کا نام اور ٹاسک بار کا آئیکن سادہ "Notes" ہو جاتا ہے۔ ٹاسک مینیجر اور اسٹارٹ مینو میں Kakurega ہی نظر آتا ہے۔
- نیا ورژن آنے پر بتاتا ہے اور آپ کے کہنے پر خود انسٹال کرتا ہے۔

Windows شروع ہونے پر کچھ نہیں چلتا۔

| رات کا انداز | Profiles |
| --- | --- |
| ![رات کا انداز](../docs/screenshots/night.png) | ![Profiles](../docs/screenshots/profiles.png) |

تصاویر میں دکھائے گئے cover art کے حقوق ان کے مصنفین اور ناشرین کے پاس ہیں۔

## Install

1. [تازہ release](https://github.com/Abudora-0/Kakurega/releases/latest) سے `Kakurega-setup.exe` download کریں۔
2. اسے چلائیں۔ Installer پر code signature نہیں، اس لیے Windows SmartScreen روک سکتا ہے۔ "More info" پھر "Run anyway" چنیں۔
3. Kakurega کھولیں۔ پہلی بار تقریباً 350 MB download ہوتا ہے۔

اگر اس PC پر آپ پہلے سے Suwayomi استعمال کرتے ہیں تو Kakurega اس کے عام data folder والی library کھولتی ہے۔ پرانا Suwayomi پہلے بند کریں، کیونکہ دو پروگرام ایک library ساتھ نہیں چلا سکتے۔ Suwayomi update کرنے سے پہلے ہر profile کا database ایک backup folder میں copy ہوتا ہے۔ یہ Suwayomi میں Washi theme شامل کر کے اسے چن بھی لیتی ہے۔ Suwayomi کی Appearance settings میں اسے بدل سکتے ہیں۔

Windows پوچھ سکتا ہے کہ SyncYomi کو firewall سے گزرنے دیں یا نہیں۔ Private network پر اجازت دیں، ورنہ فون نہیں جڑ سکے گا۔

## فون جوڑیں

1. Kakurega میں Phone کھولیں، پھر Open SyncYomi here۔ SyncYomi account اور API key بنائیں۔
2. Reader پر واپس آئیں، key کو Sync key میں paste کر کے save کریں۔
3. Komikku یا TachiyomiSY میں Data and storage کھولیں، SyncYomi چنیں، اور Phone panel والا address اور وہی key ڈالیں۔
4. Sync now دبائیں۔

فون اور PC ایک ہی Wi-Fi پر ہوں اور Kakurega کھلی ہو۔ PC فون سے زبردستی sync نہیں کرا سکتا، اس لیے button دبانے سے بچنا ہو تو فون ایپ میں automatic sync چالو کریں۔

### گھر سے باہر

PC اور فون دونوں پر [Tailscale](https://tailscale.com/download) انسٹال کریں اور ایک ہی اکاؤنٹ سے سائن ان کریں۔ پھر Phone پینل ایک دوسرا پتہ دکھاتا ہے جو Kakurega کھلا ہونے پر کہیں سے بھی کام کرتا ہے۔ فون ایپ میں وہی پتہ ڈالیں۔

## بیک اپ اور منتقلی

بیک اپ Setup میں ہے۔ فائل میں ہر پروفائل کی لائبریری، ایکسٹینشنز اور سنک کی ہوتی ہے، اور باکس پر نشان لگائیں تو ڈاؤن لوڈ کیے ہوئے چیپٹر بھی۔ یہ انکرپٹڈ نہیں، اس لیے اسے محفوظ جگہ رکھیں۔ بحالی نئے فولڈرز میں ہوتی ہے، اس لیے پرانی لائبریری کی فائلیں ڈسک پر رہتی ہیں۔

سیریز منتقل کرنے کے لیے پروفائل بٹن کھولیں، سیریز اور نئی پروفائل چنیں۔ وہ اس لائبریری سے نکل جاتی ہیں اور دوسری پروفائل کھولنے پر نظر آتی ہیں۔ فون سے شروع کرنا ہو تو فون ایپ میں بیک اپ بنائیں، پھر کسی پروفائل کو Edit کر کے اسے امپورٹ کریں۔

## Sources اور extensions

Kakurega میں کوئی manga یا extension شامل نہیں۔ وہ آپ Suwayomi میں خود ڈالتے ہیں۔ Sources panel extensions کو update اور reinstall کر سکتا ہے، مگر جو site روکتی ہو یا بند ہو چکی ہو اسے ٹھیک نہیں کر سکتا۔ ایسی series دوسرے source پر لے جائیں۔

## Source سے build کریں

Node، pnpm، Rust اور Visual Studio C++ build tools چاہئیں۔

```sh
pnpm install
pnpm dev
pnpm build
```

Installer `src-tauri/target/release/bundle/nsis/` میں بنتا ہے۔ الگ settings کے ساتھ چلانے کے لیے `KAKUREGA_HOME` میں کوئی folder دیں۔

## اعتراف اور license

Kakurega ایک آزاد project ہے، Suwayomi، SyncYomi، Komikku یا TachiyomiSY سے اس کا تعلق نہیں۔ Suwayomi اور SyncYomi ان کے اپنے releases سے download ہوتے ہیں۔ `ui/fonts` کے fonts Shippori Mincho اور Zen Kaku Gothic New ہیں (SIL Open Font License)۔ کسی بھی غیر تجارتی کام کے لیے Kakurega مفت ہے۔ آپ اسے بیچ نہیں سکتے، اس سے پیسے نہیں کما سکتے، اس کی کاپیاں نہیں بانٹ سکتے، اور اس کے code پر اپنی ایپ نہیں بنا سکتے۔ Source اس لیے public ہے کہ آپ دیکھ سکیں یہ کیا کرتی ہے، مگر یہ open source نہیں ہے۔ پوری شرائط [LICENSE](../LICENSE) (PolyForm Strict 1.0.0) میں ہیں۔

</div>
