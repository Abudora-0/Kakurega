<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">O Suwayomi como um aplicativo próprio do Windows, sincronizado com o celular e sem nada no histórico do navegador.</p>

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
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | <a href="README.es.md">Español</a> | Português | <a href="README.hi.md">हिन्दी</a> | <a href="README.ur.md">اردو</a>
</p>

Kakurega (隠れ家, "esconderijo") é um aplicativo de desktop que envolve o [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server), um servidor de mangá, e o [SyncYomi](https://github.com/SyncYomi/SyncYomi), seu servidor de sincronização. Você abre um só aplicativo e lê. Ele inicia os dois servidores e os encerra quando a janela é fechada.

![Biblioteca](../docs/screenshots/library.png)

## O que ele faz

- Baixa o Suwayomi e o SyncYomi na primeira vez e os mantém atualizados. Não é preciso instalar Java nem mais nada.
- Tem perfis, cada um com sua biblioteca, extensões e chave de sincronização. Um pode acompanhar o Komikku no celular e outro o TachiyomiSY.
- Sincroniza ao abrir e de novo ao fechar. Se o celular não sincroniza há um tempo, uma linha no topo pede para tocar em Sincronizar agora.
- Mostra onde você parou, com um botão para continuar lendo.
- Preenche um perfil a partir de um backup do Komikku ou do TachiyomiSY, e move séries de um perfil para outro sem perder onde você parou.
- Faz backup de todos os perfis em um arquivo e restaura, neste PC ou em um novo.
- Conta os capítulos por semana e lista o que você começou e largou.
- Lista extensões desatualizadas, abandonadas ou ausentes, testa suas fontes e leva você a migrar uma série quando a fonte some.
- Tem um visual de dia (Paper) e um de noite (Ink).
- Esconde e volta com Alt+Q. Dá para criar um PIN e ligar avisos de capítulos novos.
- Dá um PIN próprio a um perfil ou o esconde da lista.
- Pode se disfarçar: o título da janela e o ícone da barra de tarefas viram um simples "Notes". O Gerenciador de Tarefas e o menu Iniciar continuam mostrando Kakurega.
- Avisa quando sai uma versão nova e instala quando você mandar.

Nada é executado quando o Windows inicia.

| Noite | Perfis |
| --- | --- |
| ![Noite](../docs/screenshots/night.png) | ![Perfis](../docs/screenshots/profiles.png) |

As capas nas capturas pertencem a seus autores e editoras.

## Instalação

1. Baixe `Kakurega-setup.exe` na [versão mais recente](https://github.com/Abudora-0/Kakurega/releases/latest).
2. Execute o arquivo. O instalador não é assinado, então o Windows SmartScreen pode bloqueá-lo. Escolha "Mais informações" e depois "Executar assim mesmo".
3. Abra o Kakurega. A primeira abertura baixa cerca de 350 MB.

Se você já usa o Suwayomi neste PC, o Kakurega abre a biblioteca da pasta de dados habitual. Feche o Suwayomi antigo antes, porque duas cópias não podem dividir a mesma biblioteca. Antes de atualizar o Suwayomi, o banco de dados de cada perfil é copiado para uma pasta de backup. Ele também adiciona ao Suwayomi um tema Washi e o seleciona. Você pode escolher outro nas configurações de aparência.

O Windows pode perguntar se o SyncYomi pode passar pelo firewall. Permita em redes privadas, ou o celular não conseguirá acessar.

## Conecte o celular

1. No Kakurega, abra Phone e depois Open SyncYomi here. Crie uma conta do SyncYomi e uma chave de API.
2. Volte ao leitor, cole a chave em Sync key e salve.
3. No Komikku ou TachiyomiSY, abra Dados e armazenamento, escolha SyncYomi e informe o endereço do painel Phone e a mesma chave.
4. Toque em Sincronizar agora.

O celular e o PC precisam estar no mesmo Wi-Fi, com o Kakurega aberto. Um PC não consegue forçar o celular a sincronizar; se não quiser tocar no botão, ligue a sincronização automática no celular.

### Fora de casa

Instale o [Tailscale](https://tailscale.com/download) no PC e no celular e entre com a mesma conta nos dois. O painel Phone passa a mostrar um segundo endereço que funciona de qualquer lugar enquanto o Kakurega estiver aberto. Use esse no app do celular.

## Backup e mudanças

O backup fica em Setup. O arquivo guarda cada perfil com biblioteca, extensões e chave de sincronização, e os capítulos baixados se você marcar a caixa. Ele não é criptografado, então guarde em um lugar privado. A restauração descompacta em pastas novas, e os arquivos de biblioteca que você já tinha continuam no disco.

Para mover séries, abra o botão de perfil, escolha as séries e o perfil de destino. Elas saem desta biblioteca e aparecem quando você abrir o outro. Para começar pelo celular, faça um backup no app do celular, edite um perfil e importe.

## Fontes e extensões

O Kakurega não traz mangás nem extensões. Você os adiciona no Suwayomi. O painel Sources atualiza e reinstala extensões, mas não resolve um site que bloqueia o acesso ou saiu do ar. Migre essas séries para outra fonte.

## Compilar a partir do código

Você precisa de Node, pnpm, Rust e das ferramentas de compilação C++ do Visual Studio.

```sh
pnpm install
pnpm dev
pnpm build
```

O instalador fica em `src-tauri/target/release/bundle/nsis/`. Defina `KAKUREGA_HOME` com uma pasta para usar configurações separadas.

## Créditos e licença

O Kakurega é um projeto independente, sem vínculo com Suwayomi, SyncYomi, Komikku ou TachiyomiSY. O Suwayomi e o SyncYomi são baixados das publicações deles. As fontes em `ui/fonts` são Shippori Mincho e Zen Kaku Gothic New, sob a SIL Open Font License. Você pode usar o Kakurega de graça para qualquer fim não comercial. Não pode vendê-lo, ganhar dinheiro com ele, distribuir cópias nem criar seu próprio aplicativo a partir do código. O código fica público para você ver o que ele faz, mas não é código aberto. Os termos completos estão em [LICENSE](../LICENSE) (PolyForm Strict 1.0.0).
