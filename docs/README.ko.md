<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi를 독립된 Windows 앱으로. 휴대폰과 동기화되고 브라우저 기록에는 아무것도 남지 않습니다.</p>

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
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | 한국어 | <a href="README.es.md">Español</a> | <a href="README.pt-BR.md">Português</a> | <a href="README.hi.md">हिन्दी</a> | <a href="README.ur.md">اردو</a>
</p>

Kakurega(隠れ家, '은신처')는 만화 서버 [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server)와 동기화 서버 [SyncYomi](https://github.com/SyncYomi/SyncYomi)를 묶은 데스크톱 앱입니다. 앱 하나를 열면 바로 읽을 수 있습니다. 두 서버는 앱이 알아서 켜고, 창을 닫으면 함께 종료합니다.

![서재](../docs/screenshots/library.png)

## 하는 일

- 처음 실행할 때 Suwayomi와 SyncYomi를 내려받고 계속 최신으로 유지합니다. Java 등을 미리 설치할 필요가 없습니다.
- 프로필마다 서재, 확장 기능, 동기화 키가 따로 있습니다. 하나는 휴대폰의 Komikku, 다른 하나는 TachiyomiSY와 맞출 수 있습니다.
- 열 때와 닫을 때 동기화합니다. 휴대폰이 한동안 동기화하지 않았으면 화면 위에서 '지금 동기화'를 눌러 달라고 알립니다.
- 마지막으로 읽던 곳을 보여 주고 '이어 읽기' 버튼을 제공합니다.
- Komikku나 TachiyomiSY 백업 파일로 프로필을 채우고, 읽던 위치를 유지한 채 작품을 다른 프로필로 옮깁니다.
- 모든 프로필을 파일 하나로 백업하고, 이 PC나 새 PC에서 복원합니다.
- 주마다 읽은 화 수와, 읽다가 멈춘 작품을 보여 줍니다.
- 오래되었거나 중단되었거나 없는 확장 기능을 보여 주고, 소스를 점검하며, 소스가 사라진 작품은 옮기도록 안내합니다.
- 낮 화면(Paper)과 밤 화면(Ink)이 있습니다.
- Alt+Q로 창을 숨기고 다시 띄웁니다. PIN 잠금과 새 회차 알림도 켤 수 있습니다.
- 프로필마다 PIN을 따로 두거나 목록에서 숨길 수 있습니다.
- 위장 기능을 켜면 창 제목과 작업 표시줄 아이콘이 평범한 "Notes"로 바뀝니다. 작업 관리자와 시작 메뉴에는 Kakurega로 표시됩니다.
- 새 버전이 나오면 알려 주고, 원할 때 직접 업데이트합니다.

Windows를 시작할 때 실행되는 것은 없습니다.

| 밤 화면 | 프로필 |
| --- | --- |
| ![밤 화면](../docs/screenshots/night.png) | ![프로필](../docs/screenshots/profiles.png) |

스크린샷 속 표지의 권리는 각 작가와 출판사에 있습니다.

## 설치

1. [최신 릴리스](https://github.com/Abudora-0/Kakurega/releases/latest)에서 `Kakurega-setup.exe`를 내려받습니다.
2. 실행합니다. 코드 서명이 없어 Windows SmartScreen이 막을 수 있습니다. '추가 정보'를 누른 뒤 '실행'을 선택하세요.
3. Kakurega를 엽니다. 첫 실행 때 약 350 MB를 내려받습니다.

이 PC에서 이미 Suwayomi를 쓰고 있다면 기본 데이터 폴더의 서재를 그대로 엽니다. 두 프로그램이 한 서재를 동시에 쓸 수 없으니 기존 Suwayomi를 먼저 종료하세요. Suwayomi를 업데이트하기 전에 프로필별 데이터베이스를 백업 폴더에 복사합니다. 또한 Suwayomi에 Washi 테마를 추가해 적용합니다. Suwayomi의 화면 설정에서 다른 테마로 바꿀 수 있습니다.

Windows가 SyncYomi의 방화벽 통과를 물을 수 있습니다. 개인 네트워크에서 허용해야 휴대폰이 접속할 수 있습니다.

## 휴대폰 연결

1. Kakurega에서 Phone을 열고 Open SyncYomi here를 누릅니다. SyncYomi 계정과 API 키를 만듭니다.
2. 읽기 화면으로 돌아와 Sync key에 키를 붙여 넣고 저장합니다.
3. Komikku나 TachiyomiSY의 '데이터 및 저장공간'에서 SyncYomi를 선택하고, Phone 패널의 주소와 같은 키를 입력합니다.
4. '지금 동기화'를 누릅니다.

휴대폰과 PC가 같은 Wi-Fi에 있고 Kakurega가 열려 있어야 합니다. PC가 휴대폰을 동기화시킬 수는 없으니, 누르기 번거로우면 휴대폰 앱에서 자동 동기화를 켜세요.

### 밖에서 동기화

PC와 휴대폰에 [Tailscale](https://tailscale.com/download)을 설치하고 같은 계정으로 로그인하세요. 그러면 Phone 패널에 두 번째 주소가 표시됩니다. Kakurega가 열려 있으면 어디서든 연결되는 주소이니 휴대폰 앱에 이것을 입력하세요.

## 백업과 이동

백업은 Setup에 있습니다. 파일에는 모든 프로필의 라이브러리, 확장, 동기화 키가 담기고, 체크하면 내려받은 화도 담깁니다. 암호화되지 않으니 안전한 곳에 보관하세요. 복원은 새 폴더에 풀기 때문에 기존 라이브러리 파일은 디스크에 남습니다.

작품을 옮기려면 프로필 버튼을 열고 작품과 옮길 프로필을 고르세요. 지금 라이브러리에서 빠지고, 그 프로필을 열면 나타납니다. 휴대폰에서 시작하려면 휴대폰 앱에서 백업을 만든 뒤 프로필을 편집해 가져오세요.

## 소스와 확장 기능

Kakurega에는 만화도 확장 기능도 들어 있지 않습니다. Suwayomi에서 직접 추가합니다. Sources 패널은 확장 기능을 업데이트하고 다시 설치할 수 있지만, 접속을 차단하거나 문을 닫은 사이트는 고칠 수 없습니다. 그런 작품은 다른 소스로 옮기세요.

## 소스에서 빌드

Node, pnpm, Rust, Visual Studio C++ 빌드 도구가 필요합니다.

```sh
pnpm install
pnpm dev
pnpm build
```

설치 파일은 `src-tauri/target/release/bundle/nsis/`에 만들어집니다. `KAKUREGA_HOME`에 폴더를 지정하면 별도 설정으로 실행됩니다.

## 출처와 라이선스

Kakurega는 독립 프로젝트이며 Suwayomi, SyncYomi, Komikku, TachiyomiSY와 관련이 없습니다. Suwayomi와 SyncYomi는 각자의 릴리스에서 내려받습니다. `ui/fonts`의 글꼴은 Shippori Mincho와 Zen Kaku Gothic New이며 SIL Open Font License를 따릅니다. 비상업적 목적이라면 Kakurega를 무료로 쓸 수 있습니다. 판매하거나 수익을 내거나, 사본을 배포하거나, 이 코드를 바탕으로 다른 앱을 만들 수 없습니다. 소스는 무엇을 하는지 확인할 수 있도록 공개한 것이며 오픈 소스는 아닙니다. 전체 조건은 [LICENSE](../LICENSE)(PolyForm Strict 1.0.0)에 있습니다.
