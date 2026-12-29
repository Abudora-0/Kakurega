<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">把 Suwayomi 变成独立的 Windows 应用，与手机同步，浏览器历史里不留任何记录。</p>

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
  <a href="../README.md">English</a> | 简体中文 | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português</a> | <a href="README.hi.md">हिन्दी</a> | <a href="README.ur.md">اردو</a>
</p>

Kakurega（隠れ家，意为“藏身处”）是漫画服务器 [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server) 和同步服务器 [SyncYomi](https://github.com/SyncYomi/SyncYomi) 的桌面外壳。打开一个应用就能看漫画。它会替你启动两个服务器，关闭窗口时一并停止。

![书架](../docs/screenshots/library.png)

## 功能

- 首次启动时下载 Suwayomi 和 SyncYomi，并保持更新。无需事先安装 Java 或其他软件。
- 支持多个配置档，每个都有自己的书架、扩展和同步密钥。一个可以对应手机上的 Komikku，另一个对应 TachiyomiSY。
- 打开和关闭时各同步一次。如果手机最近没有同步，顶部会提示你点按“立即同步”。
- 显示你上次读到哪里，并提供“继续阅读”按钮。
- 用 Komikku 或 TachiyomiSY 的备份文件填充档案，也可以把作品从一个档案移到另一个，阅读进度不丢失。
- 把所有档案备份到一个文件，可在本机或新电脑上恢复。
- 统计每周阅读的话数，列出看了一半搁下的作品。
- 列出过时、停止维护和缺失的扩展，测试你的图源，图源失效时带你迁移作品。
- 有白天（Paper）和夜间（Ink）两种外观。
- 按 Alt+Q 隐藏或唤回窗口。可以设置 PIN 码，也可以开启新章节通知。
- 档案可以单独设置 PIN，也可以从列表中隐藏。
- 可以伪装：窗口标题和任务栏图标变成普通的“Notes”。任务管理器和开始菜单仍显示 Kakurega。
- 有新版本时会提醒你，你同意后自行安装。

开机时不会运行任何东西。

| 夜间模式 | 配置档 |
| --- | --- |
| ![夜间模式](../docs/screenshots/night.png) | ![配置档](../docs/screenshots/profiles.png) |

截图中的封面版权归各自的作者和出版社所有。

## 安装

1. 从[最新版本](https://github.com/Abudora-0/Kakurega/releases/latest)下载 `Kakurega-setup.exe`。
2. 运行它。安装包没有代码签名，Windows SmartScreen 可能会拦截。选择“更多信息”，再选“仍要运行”。
3. 打开 Kakurega。首次启动需要下载约 350 MB。

如果这台电脑上已经在用 Suwayomi，Kakurega 会打开它默认数据目录里的书架。请先关掉原来的 Suwayomi，两个程序不能同时使用同一个书架。更新 Suwayomi 之前，每个配置档的数据库都会复制到备份文件夹。它还会在 Suwayomi 中添加并启用 Washi 主题，可以在 Suwayomi 的外观设置里换回其他主题。

Windows 可能会询问是否允许 SyncYomi 通过防火墙。请在专用网络上允许，否则手机连不上。

## 连接手机

1. 在 Kakurega 中打开 Phone，再点 Open SyncYomi here。创建 SyncYomi 账号和 API 密钥。
2. 回到阅读界面，把密钥粘贴到 Sync key 处并保存。
3. 在 Komikku 或 TachiyomiSY 中打开“数据与存储”，选择 SyncYomi，填入 Phone 面板显示的地址和同一个密钥。
4. 点按“立即同步”。

手机和电脑要在同一个 Wi-Fi 下，并且 Kakurega 处于打开状态。电脑无法让手机主动同步，如果不想手动点，请在手机应用里开启自动同步。

### 外出时同步

在电脑和手机上安装 [Tailscale](https://tailscale.com/download)，并用同一账号登录。之后 Phone 面板会显示第二个地址，只要 Kakurega 开着，在任何地方都能连接。在手机应用里填这个地址。

## 备份与移动

备份按钮在 Setup 里。备份文件包含每个档案的书库、扩展和同步密钥，勾选后还包含已下载的章节。文件没有加密，请妥善保管。恢复时会解压到新文件夹，原有的书库文件仍留在磁盘上。

要移动作品，点开档案按钮，选择作品和目标档案。作品会从当前书库移出，打开另一个档案时出现。如果想从手机开始，先在手机应用里做备份，再编辑某个档案并导入。

## 图源与扩展

Kakurega 不附带任何漫画或扩展，需要你自己在 Suwayomi 里添加。Sources 面板可以更新和重装扩展，但无法解决网站封锁或关站的问题。请把这些作品迁移到其他图源。

## 从源码构建

需要 Node、pnpm、Rust 和 Visual Studio C++ 生成工具。

```sh
pnpm install
pnpm dev
pnpm build
```

安装包生成在 `src-tauri/target/release/bundle/nsis/`。把 `KAKUREGA_HOME` 设为某个文件夹，即可使用独立的设置运行。

## 致谢与许可

Kakurega 是独立项目，与 Suwayomi、SyncYomi、Komikku、TachiyomiSY 没有隶属关系。Suwayomi 和 SyncYomi 从它们各自的发布页下载。`ui/fonts` 中的字体是 Shippori Mincho 和 Zen Kaku Gothic New，采用 SIL Open Font License。任何非商业用途都可以免费使用 Kakurega。不得出售、借此牟利、分发副本，或基于它的代码开发自己的应用。源代码公开是为了让你看清它做了什么，但它并非开源软件。完整条款见 [LICENSE](../LICENSE)（PolyForm Strict 1.0.0）。
