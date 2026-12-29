<p align="center">
  <img src="../assets/logo.svg" width="104" alt="Kakurega">
</p>

<h1 align="center">Kakurega 隠れ家</h1>

<p align="center">Suwayomi como una aplicación propia de Windows, sincronizada con tu teléfono y sin rastro en el historial del navegador.</p>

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
  <a href="../README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.ko.md">한국어</a> | Español | <a href="README.pt-BR.md">Português</a> | <a href="README.hi.md">हिन्दी</a> | <a href="README.ur.md">اردو</a>
</p>

Kakurega (隠れ家, "escondite") es una aplicación de escritorio que envuelve [Suwayomi](https://github.com/Suwayomi/Suwayomi-Server), un servidor de manga, y [SyncYomi](https://github.com/SyncYomi/SyncYomi), su servidor de sincronización. Abres una sola aplicación y lees. Ella arranca los dos servidores y los detiene al cerrar la ventana.

![Biblioteca](../docs/screenshots/library.png)

## Qué hace

- Descarga Suwayomi y SyncYomi en el primer arranque y los mantiene al día. No hace falta instalar Java ni nada más.
- Tiene perfiles, cada uno con su biblioteca, sus extensiones y su clave de sincronización. Uno puede seguir a Komikku en tu teléfono y otro a TachiyomiSY.
- Sincroniza al abrir y otra vez al cerrar. Si el teléfono lleva tiempo sin sincronizar, una línea arriba te pide tocar Sincronizar ahora.
- Muestra dónde te quedaste, con un botón para seguir leyendo.
- Llena un perfil desde una copia de Komikku o TachiyomiSY, y mueve series de un perfil a otro sin perder por dónde ibas.
- Guarda todos los perfiles en un archivo y lo restaura, en este PC o en uno nuevo.
- Cuenta los capítulos por semana y lista lo que empezaste y dejaste.
- Enumera las extensiones desactualizadas, abandonadas o ausentes, prueba tus fuentes y te lleva a migrar una serie cuando su fuente ya no existe.
- Tiene un aspecto de día (Paper) y otro de noche (Ink).
- Se oculta y vuelve con Alt+Q. Puedes añadir un PIN y activar avisos de capítulos nuevos.
- Pone un PIN propio a un perfil o lo oculta de la lista.
- Puede disfrazarse: el título de la ventana y el icono de la barra de tareas pasan a ser un simple "Notes". El Administrador de tareas y el menú Inicio siguen diciendo Kakurega.
- Avisa cuando hay una versión nueva y la instala cuando tú lo digas.

Nada se ejecuta al iniciar Windows.

| Noche | Perfiles |
| --- | --- |
| ![Noche](../docs/screenshots/night.png) | ![Perfiles](../docs/screenshots/profiles.png) |

Las portadas de las capturas pertenecen a sus autores y editoriales.

## Instalación

1. Descarga `Kakurega-setup.exe` de la [última versión](https://github.com/Abudora-0/Kakurega/releases/latest).
2. Ejecútalo. El instalador no está firmado, así que Windows SmartScreen puede detenerlo. Elige "Más información" y luego "Ejecutar de todas formas".
3. Abre Kakurega. El primer arranque descarga unos 350 MB.

Si ya usas Suwayomi en este PC, Kakurega abre la biblioteca de su carpeta de datos habitual. Cierra antes el Suwayomi anterior, porque dos copias no pueden compartir una biblioteca. Antes de actualizar Suwayomi, copia la base de datos de cada perfil a una carpeta de respaldo. Además añade a Suwayomi un tema Washi y lo selecciona. Puedes elegir otro en los ajustes de apariencia.

Windows puede preguntar si permites que SyncYomi pase el cortafuegos. Permítelo en redes privadas o el teléfono no podrá conectarse.

## Conecta tu teléfono

1. En Kakurega, abre Phone y luego Open SyncYomi here. Crea una cuenta de SyncYomi y una clave de API.
2. Vuelve al lector, pega la clave en Sync key y guárdala.
3. En Komikku o TachiyomiSY, abre Datos y almacenamiento, elige SyncYomi e introduce la dirección del panel Phone y la misma clave.
4. Toca Sincronizar ahora.

El teléfono y el PC deben estar en la misma red Wi-Fi, con Kakurega abierto. Un PC no puede obligar a un teléfono a sincronizar; si no quieres tocar el botón, activa la sincronización automática en el teléfono.

### Fuera de casa

Instala [Tailscale](https://tailscale.com/download) en el PC y en el teléfono e inicia sesión con la misma cuenta. El panel Phone mostrará una segunda dirección que funciona desde cualquier sitio mientras Kakurega esté abierto. Pon esa en la app del teléfono.

## Copias de seguridad y traslados

La copia se hace en Setup. El archivo contiene cada perfil con su biblioteca, extensiones y clave de sincronización, y los capítulos descargados si marcas la casilla. No está cifrado, así que guárdalo en un lugar privado. Al restaurar se descomprime en carpetas nuevas, y los archivos de biblioteca que ya tenías siguen en el disco.

Para mover series, abre el botón de perfil, elige las series y el perfil de destino. Salen de esta biblioteca y aparecen al abrir el otro. Para empezar desde el teléfono, haz una copia en la app del teléfono, edita un perfil e impórtala.

## Fuentes y extensiones

Kakurega no incluye manga ni extensiones. Los añades tú en Suwayomi. El panel Sources puede actualizar y reinstalar extensiones, pero no arregla un sitio que te bloquea o que ha cerrado. Migra esas series a otra fuente.

## Compilar desde el código

Necesitas Node, pnpm, Rust y las herramientas de compilación de C++ de Visual Studio.

```sh
pnpm install
pnpm dev
pnpm build
```

El instalador queda en `src-tauri/target/release/bundle/nsis/`. Define `KAKUREGA_HOME` con una carpeta para usar ajustes aparte.

## Créditos y licencia

Kakurega es un proyecto independiente, sin relación con Suwayomi, SyncYomi, Komikku ni TachiyomiSY. Suwayomi y SyncYomi se descargan de sus propias publicaciones. Las fuentes de `ui/fonts` son Shippori Mincho y Zen Kaku Gothic New, bajo la SIL Open Font License. Puedes usar Kakurega gratis para cualquier fin no comercial. No puedes venderlo, ganar dinero con él, repartir copias ni crear tu propia aplicación con su código. El código está a la vista para que sepas qué hace, pero no es código abierto. Las condiciones completas están en [LICENSE](../LICENSE) (PolyForm Strict 1.0.0).
