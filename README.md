<p align="center">
  <img src="assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi as its own Windows app, synced with your phone, with nothing in your browser history.</p>

<p align="center">
  <a href="https://kakurega-nu.vercel.app">kakurega-nu.vercel.app</a>
</p>

<p align="center">
  <a href="https://github.com/Abudora-0/Kakurega/releases/latest"><img src="https://img.shields.io/github/v/release/Abudora-0/Kakurega?color=b5321f" alt="Latest release"></a>
  <a href="https://github.com/Abudora-0/Kakurega/releases"><img src="https://img.shields.io/github/downloads/Abudora-0/Kakurega/total?color=1c1b19" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1c1b19" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/built%20with-Tauri%202-1c1b19" alt="Built with Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Strict-b5321f" alt="PolyForm Strict license"></a>
</p>

<p align="center">
  English | <a href="docs/README.zh-CN.md">简体中文</a> | <a href="docs/README.ja.md">日本語</a> | <a href="docs/README.ko.md">한국어</a> | <a href="docs/README.es.md">Español</a> | <a href="docs/README.pt-BR.md">Português</a> | <a href="docs/README.hi.md">हिन्दी</a> | <a href="docs/README.ur.md">اردو</a>
</p>

Kakurega (隠れ家, "hideout") is a desktop wrapper for [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server), a manga server, and [SyncYomi](https://github.com/SyncYomi/SyncYomi), its sync server. You open one app and read. It starts both servers for you, and closing the window stops them.

![Library](docs/screenshots/library.png)

## What it does

- Downloads Suwayomi and SyncYomi on first start and keeps them up to date. You don't need to install Java or anything else first.
- Keeps profiles, each with its own library, extensions and sync key. One can follow Komikku on your phone and another TachiyomiSY.
- Syncs when you open it and again when you close it. If your phone hasn't synced lately, a line at the top asks you to tap Sync now.
- Shows where you stopped, with a Continue reading button.
- Fills a profile from a Komikku or TachiyomiSY backup file, and moves series from one profile to another with your place kept.
- Backs up every profile to one file and restores it, on this PC or a new one.
- Counts chapters a week and lists what you started and left.
- Lists outdated, abandoned and missing extensions, tests your sources, and takes you to move a series when its source is gone.
- Has a day look (Paper) and a night look (Ink).
- Hides and returns with Alt+Q. You can add a PIN and turn on new chapter notifications.
- Gives a profile its own PIN, or hides it from the list.
- Can disguise itself: the window title and taskbar icon become a plain "Notes". Task Manager and the Start menu still say Kakurega.
- Tells you when a new version is out and installs it when you say so.

Nothing runs when Windows starts.

| Night | Profiles |
| --- | --- |
| ![Night](docs/screenshots/night.png) | ![Profiles](docs/screenshots/profiles.png) |

Cover art in the screenshots belongs to its authors and publishers.

## Install

1. Download `Kakurega-setup.exe` from the [latest release](https://github.com/Abudora-0/Kakurega/releases/latest).
2. Run it. The installer isn't code signed, so Windows SmartScreen may stop it. Choose "More info", then "Run anyway".
3. Open Kakurega. The first start downloads about 350 MB.

If you already use Suwayomi on this PC, Kakurega opens the library in its usual data folder. Close the old Suwayomi first, because two copies can't share one library. Before Kakurega updates Suwayomi, it copies each profile's database to a backups folder. It also adds a Washi theme to Suwayomi and selects it. You can pick another under Settings, Appearance.

Windows may ask whether to let SyncYomi through the firewall. Allow it on private networks, or your phone can't reach it.

## Connect your phone

1. In Kakurega, open Phone, then Open SyncYomi here. Create a SyncYomi account and an API key.
2. Go back to the reader, paste the key under Sync key and save it.
3. In Komikku or TachiyomiSY, open Data and storage, choose SyncYomi, and enter the address from the Phone panel and the same key.
4. Tap Sync now.

The phone and the PC need to be on the same Wi-Fi with Kakurega open. A PC can't make a phone sync, so turn on automatic sync in the phone app if you don't want to tap.

### Away from home

Install [Tailscale](https://tailscale.com/download) on the PC and the phone and sign in to both with the same account. The Phone panel then shows a second address that works from anywhere while Kakurega is open. Put that one in the phone app.

## Backups and moving

Back up is under Setup. The file holds every profile with its library, extensions and sync key, and downloaded chapters if you tick the box. It isn't encrypted, so keep it somewhere private. Restoring unpacks into new folders, so the library files you already have stay on disk.

To move series, open the profile button, choose the series and the profile they go to. They leave this library and appear when you open the other one. To start from your phone instead, make a backup in the phone app, then edit a profile and import it.

## Sources and extensions

Kakurega ships no manga and no extensions. You add those in Suwayomi yourself. The Sources panel can update and reinstall extensions, but it can't fix a site that blocks you or has shut down. Move those series to another source.

## Build from source

You need Node, pnpm, Rust and the Visual Studio C++ build tools.

```sh
pnpm install
pnpm dev
pnpm build
```

The installer lands in `src-tauri/target/release/bundle/nsis/`. Set `KAKUREGA_HOME` to a folder to run with separate settings.

## Credits and license

Kakurega is an independent project and isn't affiliated with Suwayomi, SyncYomi, Komikku or TachiyomiSY. Suwayomi and SyncYomi are downloaded from their own releases. The fonts in `ui/fonts` are Shippori Mincho and Zen Kaku Gothic New under the SIL Open Font License. You can use Kakurega for free for anything noncommercial. You can't sell it, make money from it, share copies of it, or build your own app on its code. The source is public so you can see what it does, and it isn't open source. Full terms are in [LICENSE](LICENSE) (PolyForm Strict 1.0.0).
