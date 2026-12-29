<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi を独立した Windows アプリに。スマホと同期でき、ブラウザの履歴には何も残りません。</p>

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
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | 日本語 | <a href="README.ko.md">한국어</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português</a> | <a href="README.hi.md">हिन्दी</a> | <a href="README.ur.md">اردو</a>
</p>

Kakurega（隠れ家）は、漫画サーバー [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) と同期サーバー [SyncYomi](https://github.com/SyncYomi/SyncYomi) をまとめるデスクトップアプリです。アプリを一つ開けば読み始められます。両方のサーバーは自動で起動し、ウィンドウを閉じると停止します。

![ライブラリ](../docs/screenshots/library.png)

## できること

- 初回起動時に Suwayomi と SyncYomi をダウンロードし、その後も最新に保ちます。Java などを先に入れる必要はありません。
- プロファイルごとにライブラリ、拡張機能、同期キーを分けられます。一つはスマホの Komikku、もう一つは TachiyomiSY という使い方ができます。
- 開いたときと閉じるときに同期します。スマホがしばらく同期していない場合は、画面上部で「今すぐ同期」を促します。
- 前回の続きを表示し、「続きを読む」ボタンで再開できます。
- Komikku や TachiyomiSY のバックアップからプロファイルを作れます。読んだ位置を保ったまま、作品を別のプロファイルへ移せます。
- すべてのプロファイルを一つのファイルにバックアップし、この PC や新しい PC に復元できます。
- 週ごとに読んだ話数と、読みかけで止まっている作品を表示します。
- 古い、開発終了、見つからない拡張機能を一覧にし、ソースの動作を確認して、使えなくなった作品の移行へ案内します。
- 昼の見た目（Paper）と夜の見た目（Ink）があります。
- Alt+Q でウィンドウを隠したり戻したりできます。PIN ロックと新着話の通知も使えます。
- プロファイルごとに PIN を設定したり、一覧から隠したりできます。
- 偽装モードでは、ウィンドウのタイトルとタスクバーのアイコンがただの「Notes」になります。タスク マネージャーとスタート メニューには Kakurega と表示されます。
- 新しいバージョンが出ると知らせ、指示すると自分で更新します。

Windows の起動時には何も動きません。

| 夜間表示 | プロファイル |
| --- | --- |
| ![夜間表示](../docs/screenshots/night.png) | ![プロファイル](../docs/screenshots/profiles.png) |

スクリーンショット内の表紙の権利は、各作者と出版社にあります。

## インストール

1. [最新リリース](https://github.com/Abudora-0/Kakurega/releases/latest)から `Kakurega-setup.exe` をダウンロードします。
2. 実行します。コード署名がないため、Windows SmartScreen に止められることがあります。「詳細情報」から「実行」を選んでください。
3. Kakurega を開きます。初回起動では約 350 MB をダウンロードします。

この PC ですでに Suwayomi を使っている場合は、通常のデータフォルダーにあるライブラリを開きます。二つのプログラムは同じライブラリを同時に使えないので、先に元の Suwayomi を終了してください。Suwayomi を更新する前に、各プロファイルのデータベースをバックアップフォルダーにコピーします。また Suwayomi に Washi テーマを追加して選択します。Suwayomi の外観設定でいつでも変更できます。

SyncYomi がファイアウォールを通ることを許可するか、Windows に聞かれる場合があります。プライベートネットワークで許可しないと、スマホから接続できません。

## スマホをつなぐ

1. Kakurega で Phone を開き、Open SyncYomi here を押します。SyncYomi のアカウントと API キーを作ります。
2. 読書画面に戻り、キーを Sync key に貼り付けて保存します。
3. Komikku か TachiyomiSY の「データとストレージ」で SyncYomi を選び、Phone パネルのアドレスと同じキーを入力します。
4. 「今すぐ同期」を押します。

スマホと PC が同じ Wi-Fi にあり、Kakurega が開いている必要があります。PC 側からスマホに同期させることはできません。操作を省きたい場合は、スマホアプリの自動同期を有効にしてください。

### 外出先から同期

PC とスマホに [Tailscale](https://tailscale.com/download) を入れ、同じアカウントでサインインします。Phone パネルに、Kakurega が開いていればどこからでも使える二つ目のアドレスが出ます。スマホアプリにはこちらを入力してください。

## バックアップと移動

バックアップは Setup にあります。ファイルには各プロファイルのライブラリ、拡張機能、同期キーが入り、チェックすればダウンロード済みの話も入ります。暗号化されていないので、安全な場所に保管してください。復元は新しいフォルダーに展開するため、今あるライブラリのファイルはディスクに残ります。

作品を移すには、プロファイルのボタンを開き、作品と移動先を選びます。今のライブラリから外れ、移動先を開くと現れます。スマホから始める場合は、スマホアプリでバックアップを作り、プロファイルを編集して読み込みます。

## ソースと拡張機能

Kakurega には漫画も拡張機能も含まれていません。Suwayomi で自分で追加します。Sources パネルでは拡張機能の更新と再インストールができますが、アクセスを拒否するサイトや閉鎖したサイトは直せません。そうした作品は別のソースに移行してください。

## ソースからビルド

Node、pnpm、Rust、Visual Studio C++ ビルドツールが必要です。

```sh
pnpm install
pnpm dev
pnpm build
```

インストーラーは `src-tauri/target/release/bundle/nsis/` に出力されます。`KAKUREGA_HOME` にフォルダーを指定すると、別の設定で実行できます。

## クレジットとライセンス

Kakurega は独立したプロジェクトで、Suwayomi、SyncYomi、Komikku、TachiyomiSY とは関係ありません。Suwayomi と SyncYomi はそれぞれの公式リリースからダウンロードします。`ui/fonts` のフォントは Shippori Mincho と Zen Kaku Gothic New（SIL Open Font License）です。Kakurega は非商用の目的なら無料で使えます。販売、収益化、コピーの配布、このコードを元にした別アプリの作成はできません。ソースは動作を確認できるように公開していますが、オープンソースではありません。全文は [LICENSE](../LICENSE)（PolyForm Strict 1.0.0）をご覧ください。
