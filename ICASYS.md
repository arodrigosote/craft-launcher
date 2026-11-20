# ICASYS Lanzador — edición ICASYS de ArtCraft Launcher

**ICASYS Lanzador** es una versión modificada de **ArtCraft Launcher**, publicada por **ICASYS** (<https://icasys.mx>) para
uso educativo en sus aulas.

## Procedencia y atribución

- El programa original es **ArtCraft Launcher**, creado por el **equipo y la comunidad de ArtCraft**
  (<https://getartcraft.com>). Todo el mérito del software es suyo y de sus colaboradores.
- El código original está bajo licencia **MIT o Apache-2.0, a elección del usuario**
  (`LICENSE-MIT`, `LICENSE-APACHE`). Esos archivos, el aviso de copyright
  ("Copyright (c) 2026 ArtCraft Team and the ArtCraft Launcher contributors") y `NOTICE` se conservan sin cambios.
- Los materiales de terceros (fuentes, iconos, diccionarios, modelos) mantienen sus propias licencias,
  listadas en `NOTICE` y `ATTRIBUTION.md`.
- **El nombre y los logos de ArtCraft son marcas de ArtCraft Team y no se usan en esta edición.**
  Esta edición **no es un producto de ArtCraft**, ni está respaldada, patrocinada ni certificada por ellos.
  El soporte de ICASYS Lanzador lo da ICASYS, no ArtCraft.
- Esta obra está basada en ArtCraft Launcher del equipo de ArtCraft.

## Qué cambia respecto al original

Además de la identidad visible (nombre, iconos, enlaces y crédito), esta edición cambia qué instala el Lanzador y de dónde: su catálogo son las aplicaciones ICASYS (generado de `icasys-brand/apps.json`); busca las versiones en los repositorios de ICASYS en GitHub y entiende sus etiquetas (`icasys-v<versión>-<n>`) y sus paquetes (`.msi`, `.dmg`, `.deb`); no usa el servicio de versiones, el catálogo en línea ni las capturas de ArtCraft; no se actualiza solo; en Windows reconoce las instalaciones de ICASYS (`Archivos de programa\ICASYS\<app>`); en macOS abre una copia ya instalada y enlaza a la página de releases, pero no instala (las apps de ICASYS todavía no están notarizadas por Apple); y guarda sus datos, su inicio de sesión automático y su puerto local aparte de los de ArtCraft Launcher, para que los dos puedan convivir en un equipo.

## Privacidad

Sin telemetría, sin cuentas y sin servicios en la nube. ICASYS Lanzador sí se conecta a internet, porque su trabajo es buscar, descargar e instalar versiones, y solo habla con GitHub, donde ICASYS publica sus ediciones (`github.com/arodrigosote/<app>`):

- **Buscar actualizaciones:** pide a la API pública de GitHub (`api.github.com`) la última versión de cada aplicación ICASYS y del propio Lanzador. Lo hace siempre al abrirse y, con «Buscar actualizaciones: Automáticamente» (lo predeterminado), cada 12 minutos mientras está abierto, con un máximo de una consulta por aplicación y por hora. Con «Solo cuando lo pida», solo al abrirse y cuando pulsas el botón. Si la API no responde o se agotó su límite, mira la página de releases en `github.com` y su `SHA256SUMS.txt`.
- **Versiones:** al abrir la lista de versiones de una aplicación, consulta sus releases en la API de GitHub.
- **Descargas:** solo cuando pides instalar o actualizar una aplicación, desde `github.com/arodrigosote/<app>/releases/download/…` (GitHub redirige a su servidor de archivos). Antes de instalar comprueba la suma SHA-256 publicada.

No consulta ningún servidor de ArtCraft ni de Storyteller (ni su servicio de versiones, ni su catálogo, ni sus capturas de pantalla) y no se actualiza solo: si hay un Lanzador nuevo, muestra un enlace a su página de releases. GitHub recibe la dirección IP del equipo y el agente `ICASYS-Lanzador/<versión>`. En un aula que sale a internet por una sola IP, GitHub permite 60 consultas anónimas por hora para todo el grupo; al agotarlas, el Lanzador usa la página de releases (que no tiene ese límite) o las últimas respuestas guardadas. Para que una segunda copia abra la ventana de la primera, escucha en `127.0.0.1:47414` (solo desde este equipo y con una clave por usuario).

## Cómo se construye y se actualiza

La rama `icasys` es siempre **la versión de ArtCraft elegida + el commit de identidad ICASYS**. Para
actualizar se parte de una versión nueva del original, se reaplica el script de identidad y se compila
con `cargo build --release --locked`. Las versiones que usa ICASYS en sus aulas las decide ICASYS.

## Aviso

El software se ofrece "tal cual", sin garantías, igual que el original. Consulta las licencias para el detalle.
