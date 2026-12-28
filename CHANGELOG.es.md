# Novedades

Traducción al español de [CHANGELOG.md](CHANGELOG.md). Las versiones anteriores a la 1.0.0 fueron de desarrollo y no se publicaron; su historial está en `CHANGELOG.md` (en inglés).

## [1.1.12] - 2026-12-25

Una revisión completa de la 1.1.11 frente a la documentación de IRC e IRCv3. No se encontró ningún problema de seguridad; estos son los detalles de IRC que encontró, cada uno con una prueba de regresión que falla con la 1.1.11.

### Corregido

- **Un mensaje a varios destinos** (`/msg #a,#b hola`) llegaba bien a la red, pero en los otros dispositivos del usuario, en el historial y en la marca de leído aparecía como una conversación llamada «#a,#b». Ahora cada destino es su propia conversación. Con el cifrado activado, cada destino se envía por separado con su propia clave.
- **Marcas de leído** (`draft/read-marker`, las usan Goguma y gamja): la marca de cada canal llega ahora después de su JOIN y antes del final de la lista de usuarios, como exige la especificación, también al entrar en un canal y con `*` cuando no hay ninguna. Se rechazan `MARKREAD *` y las listas de destinos.
- **Las etiquetas de cliente** (como `+draft/reply`, la respuesta a un mensaje) llegan ahora a la red con PRIVMSG y NOTICE si admite `message-tags`, como exige la especificación. Más de 4094 bytes de etiquetas se rechazan con `417`, nunca se recortan.
- **Las respuestas de capacidades tras entrar** (`CAP LIST`, `CAP REQ`…) llevan el nick en lugar de `*`.
- **Repetir SASL tras entrar** responde `907` (ya has entrado) en lugar de `904`.
- **El tipo de canal** (secreto `@`, privado `*`) sigue `MODE +s`/`+p` para los dispositivos que se conectan después.
- **Un dispositivo que se conecta mientras la red se reconecta** ya no hace que otro dispositivo no se entere del nick nuevo.
- **SDK de plugins en C:** los números muy largos (`u_atoi`, `xbnc_int`, `u_num_round`) se quedan en el valor máximo en lugar de desbordarse, y se rechazan las duraciones de más de diez años. Encontrado con fuzzing de las funciones del SDK con sanitizers. Los plugins oficiales funcionan igual.

### Pruebas

- El CI ejecuta InspIRCd con su propia configuración: la imagen de Docker limita las conexiones desde una misma dirección, y las pruebas abren varias. Las pruebas con servidores reales se ejecutan una detrás de otra, y una conexión rechazada muestra el motivo que da el servidor.

## [1.1.11] - 2026-12-24

Los clientes IRC y sus scripts ven la red como si estuvieran conectados a ella directamente: la bienvenida de la propia red, con el nombre y la versión reales del servidor, tal como la describe la documentación moderna de IRC (modern.ircdocs.horse).

### Corregido

- **Los clientes recibían la bienvenida de xBNC en lugar de la de la red** (001 a 004): el nombre del servidor era la dirección de xBNC y la versión era la de xBNC, así que los scripts que leen el servidor (`$server` en mIRC) o comprueban su software (por ejemplo `ircu2.*` o `snircd`) no funcionaban. Ahora un cliente que se conecta recibe el 001 a 004 de la propia red, su ISUPPORT, su recuento de usuarios (LUSERS) y su MOTD, todo con el nombre real del servidor, y después un aviso de `*status` con el nombre y la versión de xBNC. Antes de que la red se conecte por primera vez, se envía la bienvenida de xBNC como antes.
- **Tus modos de usuario** (por ejemplo `+ix`) se envían al conectarse un cliente (RPL_UMODEIS 221) y siguen cada cambio.
- **Quién puso el tema y cuándo** (RPL_TOPICWHOTIME 333) se envía con el tema al conectarse un cliente.
- **La lista de usuarios mantiene el tipo de canal** (`=` público, `@` secreto, `*` privado) en lugar de enviar siempre `=`.
- **Los clientes con `userhost-in-names`** reciben ahora `nick!usuario@host` en la lista de usuarios al conectarse, como xBNC ya anunciaba, en lugar de solo el nick.
- **Tras una reconexión con otro nick** (porque el tuyo estaba ocupado), los clientes que seguían conectados reciben el nick nuevo con `NICK`; seguían usando el anterior.
- **TAGMSG** (avisos de «escribiendo» y reacciones, que mIRC envía con message-tags) llega a la red con sus etiquetas, y los otros clientes del usuario lo ven. En redes sin message-tags se descarta sin avisar: antes se enviaba sin sus etiquetas y el servidor respondía `421 TAGMSG Unknown command`. Los clientes sin message-tags ya no reciben TAGMSG.
- **Mensajes de canal perdidos en servidores que dan segundos enteros** (ircu, el servidor de Undernet): un mensaje llegado en el mismo segundo que algo que escribiste en ese canal se daba por leído y no se reproducía. Los mensajes recibidos en ese segundo guardan ahora la hora en que llegaron.
- **Los errores de nick al entrar** siguen la documentación de IRC: `431` si no se da nick y `432` con el nick rechazado.
- **Los parámetros de la red (005)** no se repiten cuando xBNC responde uno él mismo (`CHATHISTORY`, `MSGREFTYPES`, `BOUNCER_NETID`).

Todo con pruebas de regresión que fallan con la 1.1.10.

### Probado con clientes y servidores IRC reales

- **Clientes:** irssi, WeeChat, EPIC5 (la familia de BitchX) y HexChat a través de xBNC, y exactamente lo que envía mIRC (`testenv/clients/run.py`): entrada, canales con su tema y sus usuarios, mensajes en los dos sentidos y ninguna respuesta de error. El CI los ejecuta en las ramas de versión.
- **Servidores:** un cliente de xBNC recibe la misma bienvenida que un cliente directo del servidor (`tests/real_ircd.rs`). El CI ejecuta ahora las pruebas con servidores reales también contra ircu (el servidor de Undernet, sin CAP), Hybrid y ngIRCd, además de Ergo, InspIRCd, UnrealIRCd, Solanum y miniircd.
- **Documentado** en inglés y español: la compatibilidad con los clientes IRC y qué hace xBNC con cada capacidad IRCv3 (wiki, *Cómo funciona*).

## [1.1.10] - 2026-12-23

«Actualizar ahora» del panel ya funciona al actualizar desde la 1.1.8 o la 1.1.9 en Ubuntu, Debian y cualquier otro sistema, y un refuerzo de seguridad tras revisar uno por uno los 106 avisos abiertos del análisis de código de GitHub (CodeQL). Ninguno era una clave expuesta ni un fallo aprovechable contra un xBNC instalado; las mejoras reales están abajo, y el resto se cerraron en GitHub como falsos positivos, cada uno con su motivo escrito.

### Corregido

- **«Actualizar ahora» del panel fallaba en Ubuntu y Debian** con «El binario preparado no funciona en este sistema»: el panel descomprime la versión en `/run`, que estos sistemas montan con `noexec`, así que el programa de `bin/` no se podía ejecutar allí (ni tampoco `scripts/backup.sh`). Ahora el programa comprobado se copia a `/var/cache/xbnc` y se ejecuta desde allí, las descargas también van allí en vez de a `/tmp`, y `update.sh` ejecuta sus scripts auxiliares con `bash`. Probado en un montaje `noexec` real, con pruebas de regresión. Hasta esta versión, actualiza desde la 1.1.8 con `scripts/update.sh` como siempre (no le afecta).
- **Un arranque fallido durante una actualización ahora siempre vuelve atrás** a la versión anterior y su base de datos: si el propio `systemctl start` fallaba, `update.sh` se detenía a medias con xBNC parado. Probado de principio a fin, también desde el panel.
- **Instalar y actualizar se prueban de principio a fin en CI antes de publicar cada versión** (`testenv/e2e/run.sh`, en la rama `release/vX.Y.Z`): *Actualizar ahora* desde las dos últimas versiones publicadas con `/run` montado con `noexec`, la vuelta atrás cuando el programa nuevo no arranca, `unzip -o` encima de una carpeta anterior y una instalación limpia, con el `.zip` real. Con la 1.1.9 estas pruebas fallan exactamente como el problema que se vio.

### Seguridad

- **Las acciones de GitHub se fijan a su commit exacto** (con la versión en un comentario) en todos los flujos, en vez de una etiqueta que se puede mover como `@v7`: una etiqueta comprometida o movida de una acción de terceros ya no puede ejecutar código en las pruebas ni en la construcción de las versiones. Dependabot las mantiene al día.
- **Los flujos de CI y fuzzing reciben un token de solo lectura** (`permissions: contents: read`); solo los trabajos que necesitan más lo piden, como ya hacía el flujo de publicación.
- **Panel: las etiquetas IRCv3 que manda el servidor se guardan en un `Map`**, así que ningún nombre de etiqueta (ni siquiera `__proto__`) puede cambiar cómo se comportan los objetos del panel, mande lo que mande un servidor IRC. Con prueba de regresión.
- **CodeQL ya no analiza el código de pruebas, el fuzzing ni los ejemplos** (`.github/codeql/codeql-config.yml`), que usan claves fijas a propósito; el código del programa se sigue analizando entero con las consultas security-extended.
- **CodeQL también se ejecuta en la rama de publicación**, así que `xbnc-admin` (1.3.0) se niega a publicar una versión mientras CodeQL, Dependabot o el escaneo de secretos tengan un aviso abierto para ese código.

## [1.1.9] - 2026-12-21

Actualizar vuelve a ser rápido: el .zip de la versión trae los programas ya compilados, construidos por GitHub, como hasta la 1.1.7, así que instalar y actualizar nunca compilan en x86_64 ni en ARM, también al descomprimir el .zip encima de la carpeta de una versión anterior. Además, las versiones se publican más rápido. Para actualizar desde la 1.1.8: *Ajustes → Actualizaciones → Actualizar ahora*, o `update.sh` como siempre.

### Corregido

- **Actualizar de la 1.1.7 a la 1.1.8 compilaba xBNC desde el código** (instalando Rust, lo que en una Raspberry Pi tarda muchísimo) cuando el .zip nuevo se descomprimía encima de la carpeta del anterior: `bin/` conservaba el programa de la 1.1.7, `update.sh` lo rechazaba con razón porque no coincidía con las sumas de la 1.1.8, y entonces compilaba en vez de descargar el correcto. Ahora el .zip vuelve a traer los programas, y si alguna vez `bin/` tiene uno que no coincide, se descarga el correcto de la versión y se comprueba, en vez de compilar.

### Cambiado

- El .zip de la versión trae en `bin/` los programas para x86_64 y ARM (glibc 2.28), construidos por GitHub a partir de la etiqueta con atestación de procedencia, y sus sumas de comprobación, en `bin/SHA256SUMS`.
- El flujo de publicación construye los dos programas a la vez, instala `cargo-zigbuild` ya hecho (versiones y sumas fijas) y no vuelve a pasar las pruebas: solo publica una etiqueta cuyo commit pasó CI.
- CI también se ejecuta en las ramas `release/vX.Y.Z`: `xbnc-admin` sube allí primero una versión y la pasa a `main` solo cuando todas las comprobaciones pasan.
- Las órdenes para actualizar de las notas de la versión y del panel usan `unzip -o`, que sustituye los ficheros de la versión anterior sin preguntar.
- Pruebas: UnrealIRCd 6.2.8 y posteriores necesitan un puerto TLS y rechazan las claves de enmascarado con `cloak_none`, así que se actualizó la configuración de prueba; las pruebas de plugins ya no dependen de tener acceso a internet.

## [1.1.8] - 2026-12-18

Conexiones a los servidores IRC que prueban todas las direcciones, actualización desde el panel para las instalaciones hechas con `install.sh`, versiones construidas por GitHub con atestación de procedencia, y *Tu cuenta* y *Ajustes* en apartados que se abren y se cierran. Actualizar desde la 1.1.7 no necesita nada especial: ejecuta `update.sh` como siempre, y a partir de entonces el panel puede instalar por sí mismo las versiones siguientes.

### Corregido

- **Un servidor con varias direcciones ya no falla por culpa de la primera.** Antes, un solo límite de 30 segundos cubría toda la conexión: cuando la primera dirección de un servidor no contestaba, el tiempo se acababa ahí y las demás no se probaban nunca. Ahora cada dirección (hasta 8) tiene su propio límite de 10 segundos, con 45 segundos en total, y si una falla se prueba la siguiente.
- **El error de conexión dice qué pasó con cada dirección**, por ejemplo `irc.ejemplo.org: 2001:db8::5: no answer in 10 s; 192.0.2.5: connection refused`, en lugar de solo el último error del sistema.
- **Una dirección local (bindhost) de una sola familia ya no deja una red sin conexión.** Si desde un bindhost IPv6 (o IPv4) no se llega al servidor, xBNC prueba sus direcciones de la otra familia desde la dirección habitual de la máquina, y lo dice en los clientes. Un administrador puede apagarlo por red con `/msg *status bindfallback off` o en el panel.
- *Ajustes → Actualizaciones* mostraba la orden de una instalación nueva a las instalaciones hechas con `install.sh`; ahora muestra la orden de actualizar según cómo se instaló xBNC (`update.sh`, el gestor de paquetes o Docker).
- El límite de tres ejecuciones en cinco minutos de `xbnc-update.service` estaba en la sección equivocada de la unidad y systemd lo ignoraba.

### Añadido

- `/msg *status bindfallback [on|off]` y, en *Redes → red → Configuración → Dirección local*, un aviso cuando la dirección local y el servidor no tienen familia en común, y un interruptor para usar o no la otra familia.
- **Aviso de versión nueva** a los administradores, una vez por versión: un aviso de `*status` en sus clientes IRC, el webhook de alertas y sus propios avisos (móvil, Telegram, WhatsApp, Discord, correo o dirección web).
- **Actualizar ahora** en *Ajustes → Actualizaciones* también para las instalaciones hechas con `scripts/install.sh`: xBNC descarga el .zip de la versión, comprueba su firma Ed25519, y un ayudante con permisos de root (`xbnc-update.path` y `xbnc-update.service`, que instalan `install.sh` y `update.sh`) la vuelve a comprobar y ejecuta su `scripts/update.sh`, con copia de seguridad y vuelta atrás automática si la versión nueva no arranca. Solo se instalan versiones firmadas con la clave de las versiones; la clave de las versiones oficiales viene dentro de xBNC.
- Las notas de la versión en *Ajustes → Actualizaciones* se ven con formato (títulos, listas, código y enlaces), en el idioma del panel y sin las instrucciones de instalación.
- *Tu cuenta* y *Ajustes* se organizan en apartados que se abren y se cierran: empiezan cerrados, se recuerdan los que cada persona deja abiertos en su navegador, un enlace como `/settings#updates` abre su apartado, y funcionan con el teclado y con lectores de pantalla. Los avisos tienen un apartado por canal: móvil u ordenador, Telegram, WhatsApp, Discord, correo y tu propia dirección web.
- `packaging/release-zip.sh` y `packaging/release-notes.sh`, que usa el flujo de publicación y se pueden ejecutar a mano.

### Cambiado

- **GitHub construye las versiones a partir de la etiqueta** (`.github/workflows/release.yml`, con cada etiqueta `vX.Y.Z`): los programas para x86_64 y ARM (glibc 2.28), el .zip, `SHA256SUMS` y una atestación de procedencia (`gh attestation verify xbnc-1.1.8.zip --repo x-bnc/xbnc`), firmados si está puesta la clave de las versiones. La misma etiqueta da siempre el mismo .zip.
- El .zip ya no trae los programas: `bin/SHA256SUMS` guarda sus sumas de comprobación, y el instalador y `update.sh` descargan de la versión el de la máquina y solo lo usan si coincide (se guarda en `/var/cache/xbnc`). En otras máquinas, o si no se puede descargar, lo compilan como antes.
- Las notas de la versión en GitHub están en inglés y en español y explican cómo instalar, cómo actualizar desde una versión anterior y cómo comprobar la descarga.
- `uninstall.sh` también quita el ayudante de actualización.

## [1.1.7] - 2026-12-16

Una versión de seguridad: corrige los puntos de una revisión externa de la 1.1.6. Actualizar desde la 1.1.6 no necesita nada especial; lee *Cambiado* si un usuario que no es administrador conecta una red a esta máquina o a su red local.

### Seguridad

- **Los códigos de dos pasos incorrectos tienen un límite propio por cuenta** (10 por defecto) que ninguna dirección se salta, conocida o no, y un login por IRC con contraseña en una cuenta con verificación en dos pasos ya no borra los fallos de la dirección: alternar logins por IRC e intentos en el panel ya no permite adivinar el código. Si la cuenta no se puede leer, los comandos de administración por IRC se deniegan en lugar de permitirse.
- **Conexiones a direcciones internas solo para administradores.** Una red, un servidor de reserva o una comprobación de certificado que apunte a esta máquina o a su red local (127.0.0.1, 10.x, 192.168.x, fe80::, fc00::…) se rechaza a los usuarios que no son administradores, para que xBNC no sirva para llegar a servicios internos. Se comprueba al guardar (panel, API y `*status addnetwork` / `addserver`) y otra vez al conectar, tras resolver el nombre. Las direcciones IPv6 que llevan dentro una IPv4 (NAT64, 6to4, Teredo, `::a.b.c.d`) se comprueban por esa dirección, y 198.18.0.0/15 y 240.0.0.0/4 también cuentan como internas. `[limits] private_networks = true` en `xbnc.toml` lo permite a todos.
- **Límites de entrada.** Las direcciones IPv6 cuentan por su bloque /64 y cada cuenta tiene su propio límite (10 veces el de la IP), así que los intentos repartidos entre muchas direcciones también se detienen. El límite por cuenta solo frena a las direcciones que no han entrado en ella en los últimos 30 días: fallar a propósito no deja fuera a su dueño, los certificados de cliente nunca se ven afectados y los intentos que rechaza no cuentan contra la dirección. Los códigos de dos pasos incorrectos cuentan para la IP y para la cuenta. *Seguridad → IPs bloqueadas* muestra los bloqueos IPv6 como `/64` y los desbloquea.
- **Los códigos de dos pasos sirven una sola vez** y se comparan en tiempo constante.
- **Comandos de administración por IRC con verificación en dos pasos.** IRC no tiene segundo paso, así que en una cuenta con verificación en dos pasos los comandos de administración de `*status`, y añadir servidores en direcciones internas, necesitan entrar con un certificado de cliente (CertFP o SASL EXTERNAL); solo con contraseña responden que se use el panel. El chat del panel cuenta como entrada completa. Entrar con OpenID Connect no pide el código propio de xBNC: exige el segundo paso en el proveedor.
- **OpenID Connect.** El correo del proveedor solo se usa si viene marcado como verificado; `link_existing` solo vincula una cuenta con exactamente el mismo nombre de usuario (nunca uno sacado del correo) y nunca a un moderador o administrador; las claves del proveedor se vuelven a leer como mucho una vez por minuto.
- **Registros y captura en bruto.** `IDENTIFY`, `LOGIN`, `AUTH`, `REGISTER` y `VERIFY`, y los mensajes a los nombres cortos de los servicios (`NS`, `CS`, `MS`, `HS`, `OS`, `BS`…), se enmascaran en todos los niveles y en la captura en bruto de una red.
- **Dependencias.** `serde_json` y crates relacionados actualizados a versiones sin avisos de seguridad; las comprobaciones automáticas ejecutan `cargo audit` en cada cambio. También se actualiza la herramienta que compila el panel (vite 8.4.4): su aviso solo afectaba al servidor de desarrollo (`npm run dev`) abierto a la red, nunca al panel que reciben los usuarios.

### Cambiado

- El `Makefile` del SDK de C compila los plugins oficiales idénticos byte a byte a los del catálogo, así cualquiera puede comprobar que salen de su código.
- Un usuario que no es administrador y tiene una red que apunta a esta máquina o a su red local ya no puede conectarla. Un administrador sí puede, o se activa `[limits] private_networks = true`.

## [1.1.6] - 2026-12-15

Los comandos de `*status` que configuran una red y el bouncer, ahora también en el panel web. Actualizar desde la 1.1.5 no necesita nada especial.

### Añadido

- **Dirección local (bindhost) en el panel.** *Red → Configuración → Dirección local*: una dirección IP de este servidor o un nombre que apunte a una; vacío usa la dirección habitual. xBNC la comprueba antes de guardar, igual que `*status setbindhost`, y muestra la dirección en uso. La de todas las redes de un usuario (`setuserbindhost`) está en *Usuarios → Editar*. Solo administradores.
- **Servidores de reserva.** *Red → Configuración → Servidores*: añadir o quitar servidores que xBNC prueba por turnos cuando el principal no responde, cada uno con su puerto, TLS y contraseña, y reconectar a cualquiera de ellos (`*status addserver`, `delserver`, `jump`).
- **Certificados de confianza.** Para un servidor cuyo certificado no es válido (autofirmado, caducado): *Leer certificado* muestra su huella SHA-256 y *Confiar en este certificado* acepta exactamente ese, o se pega una huella (`*status addfingerprint`, `delfingerprint`).
- **Canales.** En *Red → Canales*: desactivar un canal guardado sin olvidarlo (`disablechan` / `enablechan`), ocultarlo en los clientes IRC mientras sigue grabando (`detach` / `attach`) y cambiar el orden con las flechas (`movechan`).
- **Reiniciar un módulo o plugin** en una red con su botón en *Módulos* (`*status reloadmod`).
- **Borrar historial de golpe**: todos los canales, todas las conversaciones privadas o todo (`clearallchannelbuffers`, `clearallquerybuffers`, `clearallbuffers`).
- **Administración**: aviso a todos los usuarios conectados y mensaje del día en *Ajustes* (`*status broadcast`, `setmotd`, `clearmotd`), y *Mover a otro usuario* en la configuración de una red (`movenetwork`).
- La API tiene las mismas rutas, documentadas en `docs/openapi.json`.

## [1.1.5] - 2026-12-09

Versión de mantenimiento. Actualizar desde la 1.1.4 no necesita nada especial.

### Añadido

- **El catálogo oficial de plugins, activo para todos.** xBNC trae la dirección y la clave pública del catálogo, así que *Plugins → Catálogo* muestra los plugins de [xbnc-plugins](https://x-bnc.github.io/xbnc-plugins/) y los mantiene al día sin tocar `xbnc.toml`. `[catalog] enabled = false` lo apaga; un `[catalog]` con `url` y `public_key` sigue usando otro catálogo, y las líneas que se añadían en la 1.1.4 siguen funcionando.
- **Aviso de plugins nuevos.** Un número junto a *Plugins* en el menú dice cuántos plugins del catálogo son nuevos o tienen versión nueva; el catálogo los marca y el número se quita al abrirlo.
- **Apoya el proyecto:** donaciones con PayPal, en la web, en la wiki, en el README y con un enlace pequeño en el pie del panel.
- `*status setbindhost` y `setuserbindhost` aceptan también un nombre de este servidor (por ejemplo `setbindhost bnc.example.org`), no solo una dirección IP. El nombre se resuelve en cada conexión, y con dirección IPv4 e IPv6 cada servidor usa la de su familia.
- Wiki: una guía de IPv6 (xBNC escuchando en IPv6, el registro AAAA, el DNS inverso y el ident por IPv6).

### Cambiado

- `update.sh` configura los ident igual que el instalador: instala oidentd si falta, o usa el que ya hay. `--no-ident` lo omite.
- Los secretos guardados en *Notificaciones* (token del bot de Telegram, token de WhatsApp, contraseña del correo) se muestran como un campo vacío con sus últimos caracteres, así que pegar uno nuevo lo sustituye entero en vez de añadirse al anterior.

### Corregido

- Wiki: la firma del catálogo se publica como `index.json.sig`, no `index.sig`.

## [1.1.4] - 2026-12-04

Versión de mantenimiento. Actualizar desde la 1.1.3 no necesita nada especial.

### Añadido

- **Ausente desde cuándo.** El módulo de ausencia automática puede añadir al mensaje de ausencia cuándo te fuiste, en la zona horaria de tu cuenta: «Ausente (desde el 12/03/2026 6:25 PM CET)». Mes/día/año por defecto, o día/mes/año (03/12/2026 18:25). Desactivado por defecto.
- **Programa ya compilado para ARM de 64 bits** (Raspberry Pi 3, 4, 5 y Zero 2 con el sistema de 64 bits, VPS ARM) en el .zip, junto al de x86_64. Instalar y actualizar en esas máquinas ya no compila xBNC: tarda segundos, como en un PC o un VPS.
- **Botón de descarga** en la web, que lleva siempre a la última versión publicada.
- Wiki, guías para principiantes: certificado verificado (de la IP a un dominio), tu propio host con DNS inverso, y qué revisar cuando tu cliente IRC no conecta.

### Cambiado

- **Los ident se configuran solos.** El instalador configura oidentd (lo instala si falta, o configura el que ya hay) para que cada red muestre el ident que tiene puesto, sin la `~`; `--no-ident` lo omite. `update.sh` lo activa cuando oidentd está instalado.
- La sección de GitHub Sponsors queda oculta hasta que estén listas las otras formas de apoyar el proyecto.

### Corregido

- `scripts/ident.sh` se paraba con «Otro programa responde en el puerto 113» cuando oidentd lo arranca su socket de systemd (systemd tiene el puerto para él).

## [1.1.3] - 2026-12-03

Versión de mantenimiento: en servidores con oidentd, las redes muestran el ident que puso cada usuario, sin la `~`. Actualizar desde la 1.1.2 no necesita nada especial; el ident sigue desactivado hasta que lo actives.

### Corregido

- Con oidentd en el servidor, todas las conexiones salían con el ident `xbnc` (el usuario de sistema con el que funciona xBNC) en lugar del que tiene puesto la red. Con el ident activado, xBNC le dice a oidentd el ident de cada conexión, así que las redes muestran `luis@…` sin la `~`. Se activa con `sudo ./scripts/ident.sh` (o `--ident` en el instalador): instala oidentd si falta, respeta el que ya tengas y solo cambia lo necesario, con copia de cada archivo. `sudo ./scripts/ident.sh --off` lo deja todo como estaba. `update.sh` lo indica cuando encuentra oidentd.
- `install.sh --reconfigure` conserva la sección `[ident]`.

## [1.1.2] - 2026-12-02

Versión de mantenimiento que corrige las comprobaciones automáticas pendientes en GitHub. Actualizar desde la 1.1.1 no necesita nada especial.

### Corregido

- La imagen de Docker vuelve a construirse: le faltaban las traducciones y los plugins de ejemplo incluidos.
- El panel traduce los errores de la foto de perfil (demasiado grande, tipo incorrecto, dañada…), que salían en inglés.
- Comprobaciones automáticas en GitHub: la revisión de textos del panel, las pruebas con UnrealIRCd recientes (ahora exige un módulo de cloaking) y una espera demasiado corta para máquinas de CI ocupadas.

## [1.1.1] - 2026-12-01

Versión de mantenimiento: todos los comandos de IRC en el chat del panel, y ayuda con Gmail y otros proveedores de correo. Actualizar desde la 1.1.0 no necesita nada especial.

### Añadido

- El chat del panel acepta todos los comandos de IRC, como un cliente: /whois, /whowas, /oper, /kill, /list, /motd, /stats, /wallops y cualquier otro. Las respuestas del servidor salen en la conversación donde se escribió el comando (WHOIS y LIST como frases claras), y también tus propios modos y los wallops. Atajos nuevos: /quote (o /raw) envía una línea tal cual, /ctcp, /ns, /cs, /ms, /hs y /bs para los servicios, /names y /clear. Solo se quedan fuera los comandos de la propia conexión (/quit, /pass, /user, /cap…).
- Notas para los proveedores de correo conocidos bajo los campos del servidor de correo: Gmail, Yahoo e iCloud necesitan una contraseña de aplicación (con cómo crearla y el servidor y puerto correctos), y Outlook.com y Hotmail ya no aceptan contraseñas desde otros programas.
- Una guía en la wiki para enviar correo con Gmail y una contraseña de aplicación, con los datos de otros proveedores.

### Corregido

- Un /list de una red grande (decenas de miles de canales) ya no desconecta a un cliente lento: si su conexión no da abasto, xBNC deja canales fuera y al final dice cuántos. Sus respuestas solo van al dispositivo que lo pidió. El chat del panel muestra los 500 primeros canales y cómo acotar la lista.
- La imagen de Docker vuelve a construirse (le faltaba el SDK de plugins, que forma parte del workspace).
- Los plugins compilados con Rust o clang recientes cargan: usan por defecto los tipos de referencia de WebAssembly, que el entorno aislado ahora acepta, con los mismos límites de tablas. El SDK sigue compilando para el juego de instrucciones básico, así que sus plugins también cargan en xBNC anteriores.
- El motor de WebAssembly pasa a wasmi 2.0.4 (sus autores retiraron la 2.0.0).
- El paquete .deb apunta a https://xbnc.org, y el script de paquetes construye el .deb o el .rpm según lo que permita la máquina.
- Comprobaciones automáticas de GitHub: un aviso nuevo de clippy, las pruebas con UnrealIRCd y Solanum, un límite de tiempo demasiado justo para máquinas ARM, y Dependabot ahora propone actualizaciones una vez al mes y sin versiones mayores.

## [1.1.0] - 2026-11-24

Recuperación de contraseña por correo, el servidor de correo desde el panel, avisos más finos (palabras clave, no molestar, WhatsApp), listas de bloqueo DNS, SASL SCRAM-SHA-256, entrada con certificados del cliente IRC y un chat del panel mejor. Actualizar desde la 1.0.0 no necesita nada especial: `update.sh` actualiza la base de datos y vuelve atrás solo si algo falla.

### Añadido

- Chat del panel: al pulsar en una persona del canal se abren sus opciones: mensaje privado y, para los operadores del canal, dar o quitar op y voz, expulsar, expulsar con un mensaje y expulsar y banear (primero se pide el motivo; el ban usa `*!*@host` cuando se conoce el host). Los halfops pueden dar voz, expulsar y banear. La lista de personas sigue los cambios de modo al momento y muestra todos los rangos (`@+`).
- Chat del panel: las entradas, salidas y desconexiones muestran quién y desde dónde: «bob (bob@203.0.113.7) ha entrado en #xbnc», al momento y en el historial.
- Chat del panel: una X cierra una conversación privada (en la lista y en su cabecera). El historial se conserva y la conversación vuelve sola cuando llega un mensaje nuevo.
- Servidor de correo desde el panel: los superadministradores ponen el servidor SMTP en *Ajustes → Correo (SMTP)* (servidor, puerto, STARTTLS/TLS/ninguna, usuario, contraseña guardada cifrada y remitente) con un botón de correo de prueba, sin tocar `xbnc.toml` ni reiniciar. `[smtp]` de `xbnc.toml` sigue funcionando y se usa mientras no haya nada guardado en el panel. Una contraseña guardada solo se reutiliza para el mismo servidor y usuario.
- Cada usuario puede enviar sus correos con su propio servidor de correo (*Tu cuenta → Avisos*): solo TLS o STARTTLS, puertos 465, 587, 25 o 2525, solo direcciones públicas (se vuelve a comprobar al conectar), contraseña guardada cifrada y nunca mostrada.
- Recuperar la contraseña por correo: un correo de recuperación en *Tu cuenta* (cambiarlo pide la contraseña actual) y «¿Has olvidado tu contraseña?» en la página de entrada. El enlace funciona una vez, durante 30 minutos, solo vale el más nuevo, cualquier contraseña nueva lo anula, la respuesta es la misma exista o no la cuenta, y al cambiarla se cierran todas las sesiones; el dueño recibe un correo que se lo cuenta. Solo se ofrece con servidor de correo y dirección pública (`public_url`). Las cuentas cuya contraseña está en LDAP no se restablecen aquí.
- Correo al crear usuarios: los administradores pueden poner el correo de recuperación de un usuario nuevo y enviarle una invitación (un enlace válido 48 horas para elegir su propia contraseña, así nadie más la conoce). En *Editar* pueden verlo, cambiarlo y volver a enviar el enlace. Quien no tenga correo de recuperación ve un recordatorio en Inicio.
- Avisos más finos (*Tu cuenta → Avisos*): tus propias palabras clave avisan como tu nick (palabras completas, mayúsculas o minúsculas, hasta 20); horario de no molestar en tu zona horaria (puede pasar de medianoche); y conversaciones silenciadas: una campana en la cabecera del chat silencia un canal o un privado, y desde los ajustes se puede silenciar una red entera.
- Avisos de inicio de sesión: cada usuario puede recibir un aviso cuando alguien entra en su cuenta (panel o cliente IRC) desde una dirección nueva (no usada en los últimos 90 días, la opción por defecto), siempre o nunca, por sus canales de avisos. Los administradores también pueden recibir aviso de las entradas desde direcciones nuevas (*Ajustes → Avisos de alertas*), por IRC y por el webhook de alertas.
- Avisos por WhatsApp con la API de WhatsApp Business Cloud (*Tu cuenta → Avisos*): tu token de acceso (guardado cifrado, nunca se muestra), el ID del número de teléfono y el número de destino, como mensaje normal o con una plantilla aprobada.
- Nuevas alertas para administradores (*Ajustes → Avisos de alertas*): certificado TLS a punto de caducar (14 días por defecto), poco espacio libre en disco (500 MB por defecto) y copia de seguridad automática fallida, por IRC y el webhook de alertas.
- Listas de bloqueo DNS (DNSBL) en *Seguridad*: se rechazan las entradas desde direcciones que salen en DroneBL (o las listas que elijas), en el panel y en IRC. Desactivado por defecto, con excepciones (CIDR), caché y un botón para comprobar una dirección. Si una lista no contesta, la entrada sigue adelante.
- SASL SCRAM-SHA-256 hacia las redes IRC: se usa en lugar de PLAIN cuando la red lo ofrece, así la contraseña nunca viaja; si la red lo rechaza, xBNC vuelve a PLAIN.
- Entrar desde un cliente IRC con un certificado TLS de cliente (CertFP): añade su huella en *Tu cuenta → Certificados del cliente IRC* (se pide la contraseña) y conecta con SASL EXTERNAL o sin contraseña. Solo en el puerto TLS de IRC (no en el puerto compartido con el panel).
- Tráfico en bruto de una red (*Redes → red → Tráfico en bruto*): graba lo que se envían xBNC y el servidor, hasta 30 minutos o 2000 líneas, con las contraseñas ocultas, para averiguar por qué falla algo.
- Los canales separados vuelven solos con más reglas: cuando alguien escribe una de tus palabras o cuando el canal se anima (un número de mensajes en pocos minutos), además de las menciones y los nicks elegidos.
- `scripts/security-check.sh` ejecuta cargo audit, cargo deny, clippy estricto, cargo geiger, fuzzing, npm audit, shellcheck y gitleaks con un resumen por gravedad, y GitHub lo ejecuta cada semana junto con CodeQL y Dependabot.

### Cambiado

- El asistente de redes se organiza por servicios (SASL, NickServ, X, Q y AuthServ) en lugar de una lista de redes: eliges cómo te identifica la red y escribes su servidor. Las redes ya añadidas no cambian.
- Instalador y actualizaciones en un clon de git: `git pull && sudo ./scripts/update.sh` usa ahora el programa que corresponde al código. Una compilación local más antigua que el código se vuelve a compilar en vez de reutilizarse, y una compilación al día se prefiere a la que viene hecha en `bin/` cuando es más nueva.
- Un clon de git limpio y justo en una etiqueta de versión descarga el programa oficial de esa versión para la máquina (x86_64 o ARM) en vez de compilarlo, tras comprobarlo con el `SHA256SUMS` de la versión y su número de versión. Un clon con cambios locales, en otro commit o de otro origen se compila como antes. La descarga se guarda en `/var/cache/xbnc`.
- `--reconfigure` mantiene los puertos actuales (un puerto, o los del panel e IRC) como valores por defecto de las preguntas, en vez de los de fábrica.
- El puerto IRC sin cifrar (`--plain-port`) se comprueba como los demás: si está en uso o coincide con otro puerto de xBNC, el instalador ofrece el siguiente libre (o desactivarlo) en vez de escribir una configuración que no arrancaría.
- El resumen final del instalador muestra la dirección de la red local solo cuando es privada, y la nota del router solo cuando la dirección es privada.
- El instalador y `update.sh` ya no usan un programa ya compilado de `bin/` que no sea de la versión que se instala (una carpeta de un `.zip` antiguo actualizada con git), así que una versión nueva nunca puede sustituirse por un programa más antiguo.
- Los avisos de actualización consultan el repositorio oficial (`x-bnc/xbnc`) cuando no hay ninguno configurado, así funcionan desde el principio.
- La descripción de la API en `/api/openapi.json` lleva siempre la versión en marcha y documenta todas las rutas nuevas.
- Esquema 14 de la base de datos (correo de recuperación, enlaces de recuperación e invitación, certificados de cliente); se actualiza solo, y `update.sh` restaura la base de datos anterior si la versión nueva no arranca.
- Desplazamiento del chat del panel: los mensajes nuevos ya no mueven la vista mientras lees los anteriores (un botón «Mensajes nuevos» te lleva abajo), solo se desplaza el cuadro de mensajes, cargar mensajes anteriores mantiene tu sitio, y los canales con miles de personas siguen fluidos.
- *Sistema* en Inicio: los medidores muestran la media de los últimos dos minutos, el pico y el total desde que arrancó xBNC, en vez de la última muestra de 2 segundos (que marcaba 0 casi siempre con poca actividad). Los mensajes se cuentan por minuto, los valores pequeños se ven como «<1 B/s» en vez de 0, y el chat del panel cuenta como tráfico de cliente.

### Corregido

- Los cambios hechos desde el panel o la línea de comandos (la foto de perfil, los ajustes, las redes, los usuarios) se escriben en disco al momento (SQLite `synchronous=FULL`), así que no se pierden si la máquina se apaga enseguida, como una máquina virtual que se para desde su anfitrión. El historial de mensajes sigue escribiéndose por lotes, así que el rendimiento no cambia.
- La foto de perfil no salía justo después de entrar (volvía al recargar o al cambiar el idioma): la respuesta al entrar ya la incluye, como el resto de la sesión.
- Correos con acentos (textos en español): el asunto se codifica como pide el estándar (RFC 2047) y el texto va en UTF-8 base64, así que «sesión» ya no sale como «sesiÃ³n» en los programas de correo.
- PostgreSQL: mover por segunda vez la marca de leído de una conversación fallaba («column reference ts is ambiguous»), así que lo leído en un dispositivo no se guardaba para los demás. SQLite no estaba afectado.
- La CPU marcaba casi 0 con más de un panel abierto (cada uno reiniciaba la medida), y la memoria salía por debajo de la real en máquinas con páginas de más de 4 KiB, como la Raspberry Pi 5.

## [1.0.0] - 2026-11-21

Primera versión completa y la primera estable, probada en redes reales con todo el plan de pruebas (`testenv/real/PLAN.md`).

### Añadido

- Un solo puerto para el panel e IRC (`[web] shared = true`, en el instalador `--single-port N`): los navegadores ven el panel y los clientes IRC el bouncer, con el mismo certificado; `http://` se envía a `https://`, y a un cliente IRC sin SSL se le pide que lo active.
- El instalador pregunta los puertos (uno para todo, o uno para el panel y otro para IRC), rechaza los que los navegadores no abren (6667, 6697…) y los que ya están en uso, y rechaza las opciones de puertos que una configuración existente no aplicaría (sin `--reconfigure`).
- Puertos de DCC: el instalador escribe `[dcc] ports = "50000-50100"` y los abre en el cortafuegos (`--dcc-ports A-B|off`).
- Let's Encrypt por DNS para máquinas sin el puerto 80 (`--dns cloudflare|digitalocean|ovh|linode|rfc2136 --dns-credentials FICHERO`, o preguntado en el instalador).
- Foto de perfil en *Tu cuenta*: se recorta a 256×256 en el navegador y xBNC la guarda después de comprobar su formato real (PNG, JPEG o WebP, como mucho 256 KB y 1024×1024); la ven en el panel el usuario y los administradores (`PUT/DELETE /api/v1/me/avatar`, `GET/DELETE /api/v1/users/{id}/avatar`).
- La versión aparece en todas partes como `xBNC v1.0.0 - https://xbnc.org` (panel, página de acceso, bienvenida de IRC, `/msg *status version`), tomada de la versión del código: también es la respuesta CTCP VERSION por defecto (se puede cambiar en el módulo CTCP; `{version}` se sustituye por la versión en marcha) y el mensaje de QUIT que envía xBNC cuando deja una red (desconexión, reconexión, red desactivada, apagado).
- Catálogo oficial firmado de plugins: cuando su clave está puesta, xBNC lo consulta una vez al día y actualiza los plugins instalados que tengan allí una versión más nueva, después de comprobar la firma Ed25519 y cada SHA-256.
- Instalación sin instalar nada antes: el .zip trae el programa ya preparado para x86_64 en `bin/` (funciona en cualquier distribución desde 2019, glibc 2.28 o posterior, y se comprueba con `bin/SHA256SUMS` antes de usarlo). En otras máquinas, o con `--build`, el instalador ejecuta el nuevo `scripts/prereqs.sh`, que instala las herramientas de compilación con el gestor de paquetes del sistema (apt, dnf, yum, pacman, zypper o apk) y Rust con rustup, y compila el programa como dueño de la carpeta del código, nunca como root. Avisa si no hay memoria o disco suficientes para compilar. `update.sh` obtiene el programa de la misma forma. `prereqs.sh --check` dice lo que falta sin instalar nada.
- El instalador habla el idioma elegido para la instalación, y el inglés es el predeterminado. En una terminal lo pregunta primero, con un menú de los ficheros de idioma (`locales/*.json`); `--language CÓDIGO` lo elige sin preguntar. Ese idioma pasa a ser el predeterminado de xBNC, y un idioma que no viene incluido se instala en `/etc/xbnc/locales`. Los textos del instalador, de `prereqs.sh` y de `update.sh` están en una sección nueva `installer` de los ficheros de idioma, así que traducir xBNC a un idioma traduce también su instalador. Se leen solo con bash y awk, y `xbncd locales check` los comprueba como el resto de textos.
- El logo oficial en el panel (página de acceso, menú lateral y cabecera del móvil, con letras oscuras en el tema claro y blancas en el oscuro), como icono del panel, de la pestaña del navegador y de la app instalada en el móvil, en la wiki, en la web y en el README.
- La documentación en español en `docs/es/`, generada desde la wiki en español como la inglesa en `docs/`.
- `/msg *status joinnow`: entra en los canales en espera al momento, sin esperar al host oculto.
- Diez módulos nuevos:
  - Login en servicios: X con Login on Connect, NickServ, Q y AuthServ, esperando al host oculto antes de entrar en los canales, y recuperación del nick.
  - Invitación y desbaneo con X, ChanServ o Q.
  - Codificación de caracteres (Latin-1 y Windows-1252).
  - Canales desacoplados (`/quote DETACH #canal`).
  - Ocultar canales con inundación.
  - Quitar colores.
  - Recuperar el op cuando te quedas solo.
  - Cifrado FiSH (ECB y CBC) con intercambio de claves DH1080 (`/msg *crypt`).
  - Ignorar, con SILENCE donde la red lo tiene (`/msg *ignore`).
  - Tareas programadas en tu zona horaria.
- Diez plugins oficiales nuevos: trivial, saludos, títulos de enlaces, factoides, el tiempo, noticias RSS/Atom, karma, citas, palabras prohibidas y juegos (ahorcado, bola 8 mágica y piedra, papel o tijera).
- IRCv3 con el servidor: `multi-prefix`, `extended-join`, `away-notify`, `account-notify`, `account-tag`, `chghost`, `userhost-in-names`, `invite-notify`, `setname` y `cap-notify`. También se ofrecen a los clientes, y los que no los piden reciben los mensajes de siempre.
- Zona horaria por usuario (Tu cuenta): ficheros de log y tareas programadas en tu hora local.
- Informe de pruebas (Tu cuenta y `GET /api/v1/diagnostics`): capacidades, ISUPPORT y estado del login de cada red, sin contraseñas ni mensajes.
- Política de seguridad (`SECURITY.md`) y plan de pruebas en redes reales (`testenv/real/PLAN.md`).
- Documentación completa en inglés en `docs/` (instalación, clientes, redes, comandos, panel, módulos, plugins, seguridad, configuración, administración, datos, API, arquitectura, modelo de amenazas, rendimiento, pruebas y problemas frecuentes), generada desde la wiki en inglés, más `docs/STATUS.md`. README, CONTRIBUTING, SECURITY y el plan de pruebas en inglés, y una plantilla de «Informe de pruebas» para las issues de GitHub.
- Asistente de redes: las redes con X usan el puerto 6667 sin TLS cuando la red no lo ofrece.
- Los ajustes secretos de los módulos (contraseñas y claves) se guardan cifrados y el panel no los vuelve a mostrar.
- Los plugins pueden pedir eventos de temporizador cada 5 a 60 segundos (`timer_secs`).
- `*status` completo, con 64 comandos:
  - Ayuda agrupada en secciones, con los nombres de los comandos en negrita y columnas alineadas, en inglés y español. Solo muestra lo que tu cuenta puede usar. `help <comando>` explica uno con un ejemplo, y `help <palabra>` busca.
  - También se aceptan los nombres que usan otros bouncers (`ListChans`, `ListMods`, `AddTrustedServerFingerprint`…), sin distinguir mayúsculas.
  - Servidores de reserva por red (`addserver`, `delserver`, `servers`, `jump servidor`). Si un servidor falla, xBNC prueba el siguiente al momento.
  - Certificados de servidor de confianza por su huella SHA-256 (`addfingerprint`), para redes con un certificado autofirmado.
  - Dirección local (vhost) por red y por usuario (`setbindhost`, `setuserbindhost`), solo administradores.
  - Canales desactivados que siguen guardados (`disablechan`, `enablechan`) y orden de entrada (`movechan`, `swapchans`). También `nicks`, `topics`, y `attach` y `detach` con comodines.
  - Historial: `playbuffer`, `clearbuffer` con comodines, `clearallbuffers`, `clearallchannelbuffers`, `clearallquerybuffers` y `setbuffer`.
  - `addnetwork` y `delnetwork` (con confirmación), `availmods`, `reloadmod` y `uptime`.
  - Administración: `users`, `allnetworks`, `clients <usuario>`, `traffic`, `broadcast`, `movenetwork`, `rehash`, `listports`, el mensaje del día del servidor (`setmotd`, `addmotd`, `clearmotd`, `showmotd`), `restart` y `shutdown`.
- El panel marca los canales desactivados.
- Traducciones en ficheros: todos los textos de xBNC (panel, página de acceso, mensajes de IRC, ayuda de `*status`, módulos) están en `locales/<código>.json`, con el inglés como base y el español incluido.
  - Un idioma nuevo se añade copiando su fichero en `/etc/xbnc/locales/` (`locales_dir` en xbnc.toml o `XBNC_LOCALES_DIR`), sin recompilar, y aparece en todos los selectores de idioma y en `/msg *status language`. Se lee al arrancar y al recargar (`systemctl reload` o `/msg *status rehash`).
  - Lo que le falte a una traducción se muestra en inglés. Se ignoran los textos con saltos de línea, caracteres de control o marcadores distintos de los del inglés.
  - `xbncd locales check` comprueba un fichero (lo que falta, lo que sobra, marcadores y etiquetas de negrita) y `xbncd locales list` muestra los idiomas instalados con su parte traducida.
  - `TRANSLATING.md`: guía para traductores.
  - API pública `GET /api/v1/i18n` y `GET /api/v1/i18n/{code}`.
- Wiki en inglés y español en https://xbnc.org/wiki/, una web propia que cualquiera puede leer sin instalar xBNC: una página por tema (primeros pasos, uso de xBNC, funciones, administración, desarrollo, referencia, ayuda y proyecto), búsqueda en toda ella, y las páginas del proyecto (novedades, hoja de ruta, cómo contribuir, política de seguridad y licencia).
- Los 18 plugins oficiales vienen instalados: xBNC instala los que falten en el primer arranque y después de cada actualización, y actualiza los antiguos. Quedan desactivados en todas las redes hasta que cada usuario los activa. Uno desinstalado a propósito no vuelve hasta la siguiente versión.

### Corregido

- El tiempo, los títulos de enlaces y las noticias no respondían nunca: los plugins oficiales que salen a internet se instalaban sin sus sitios aprobados, así que se rechazaba cada petición. Ahora vienen aprobados (las instalaciones anteriores se reparan una vez); un sitio bloqueado por un administrador sigue bloqueado.
- Noticias: con más de una fuente solo se consultaba la primera, y cada minuto en lugar de cada intervalo. Una fuente que no se puede leer se le dice al usuario una vez y la muestra `/msg *news list`.
- Títulos de feeds y de páginas: se decodifican las entidades numéricas (`&#8217;`, `&#x2014;`) y el CDATA después de un salto de línea.
- Las peticiones web de los plugins siguen hasta 3 redirecciones, solo por https y solo a sitios aprobados (feeds que cambian de dirección, artículos de Wikipedia que son redirecciones).
- Los plugins oficiales se sustituyen por los que trae xBNC también cuando el número de versión es el mismo pero el fichero trae un arreglo.
- Las redes cuyos servicios atienden en NickServ se identifican con NickServ: «Automático» y el asistente de redes lo usan, y las redes añadidas antes con un login de AuthServ se envían a NickServ.
- Idioma: cambiarlo en *Ajustes* no se aplicaba a quien había elegido un idioma en la página de acceso (el panel seguía en ese). Ahora se guarda y se aplica al pulsarlo, también a quien lo cambia.
- Los plugins seen, remind, tell, poll, chanstats y antiflood activados en la 0.8.0 guardaban «es» como idioma y seguían en español después de cambiar a inglés. Al actualizar se borra ese valor antiguo y responden en el idioma de cada usuario.
- Prueba automática del cambio de idioma en el panel (`testenv/ui/language_check.py`).
- Host oculto: con `/mode $nick +x` en los comandos al conectar, se entraba en los canales antes de que la red ocultara el host, así que la IP real se veía en todos los canales. Ahora no sale ningún JOIN (los canales guardados, los de los comandos al conectar, los de un cliente o las reentradas) hasta que la red confirma el host oculto (396). El módulo Login en servicios con «Ocultar mi IP» se comporta igual: si después de la espera el host sigue sin ocultarse (un login de X fallido, por ejemplo), los canales siguen esperando y `*status` explica por qué, en lugar de entrar con la IP real. El nuevo `/msg *status joinnow` entra igualmente.
- Los errores de login en IRC dicen qué está mal y cómo arreglarlo, en el idioma del servidor: usuario o contraseña incorrectos con el formato correcto, las redes de la cuenta cuando la red no existe, y cuánto tiempo queda bloqueada una dirección y dónde desbloquearla. Copiar la contraseña de ejemplo («YOUR_PASSWORD») se explica y ya no cuenta como intento fallido, así que un cliente que reintenta con ella ya no bloquea la dirección en IRC ni en el panel.
- El mensaje de dirección bloqueada del panel dice la IP, los minutos que faltan, que un cliente que reintenta con una contraseña equivocada también cuenta, y dónde levanta el bloqueo un administrador.
- «Conecta tu cliente IRC» muestra los datos reales: el dominio o la IP indicados en la instalación (no la dirección con la que se haya abierto el panel), el puerto IRC, si el certificado es válido para ese nombre (y si no, cómo aceptarlo), y la dirección de la red local con el puerto sin SSL para conectar desde casa. El nombre del dispositivo y la contraseña se escriben en el panel para formar la contraseña de servidor completa (la contraseña no se envía ni se guarda). Antes siempre decía «laptop» y «YOUR_PASSWORD». La lista de pasos de cada cliente ya no junta pasos.
- `xbncd info` muestra la dirección que usan los clientes (el dominio o la IP configurados), la dirección de la red local, y la contraseña de servidor de cada red de cada usuario. El resumen del instalador explica dónde conectar desde internet y desde la red local.
- El certificado autofirmado de una instalación con dominio cubre también las direcciones locales de la máquina.
- La dirección del panel que muestran `xbncd info`, `xbncd setup-code`, el log y el fichero del código de configuración es la indicada en la instalación (`--ip` o el dominio), no la dirección local que indica la máquina.
- El resumen del instalador ya no dice que xBNC está en marcha cuando no se arrancó el servicio (`--no-start`, o sin systemd), y dice cómo arrancarlo.
- `xbncd info`, `setup-code`, `audit`, `check-config`, `locales` y `release` terminan sin ruido cuando su salida va a `head` u otro lector que cierra antes, en lugar de mostrar un error «Broken pipe» con traza.
- El instalador instala sus paquetes también en Arch (pacman) y openSUSE (zypper).
- Chat web en el móvil: un nombre de canal largo se corta con «…» en lugar de dibujarse debajo de tu nick, y la lista de redes ocupa menos.
- Chat web: en el móvil y en pantallas estrechas la lista de personas del canal empieza cerrada, para que los mensajes tengan todo el ancho; se abre con su botón. En un ordenador empieza abierta, como antes.

### Seguridad

- Login en servicios: en las redes sin NickServ la opción «Automático» nunca envía la contraseña, porque cualquiera podría usar ese nick; xBNC lo dice en *status y en el log.
- Cifrado FiSH: el intercambio de claves DH1080 acepta 5 peticiones por minuto y 100 claves por sesión, y el texto descifrado no puede contener saltos de línea ni caracteres nulos.

### Cambiado

- Cambiar el nombre de una red ya no corta la conexión.
- Las posiciones del historial se guardan cada 5 segundos en lugar de cada 30: se repite mucho menos después de una parada brusca.
- La búsqueda también encuentra trozos del medio de una palabra cuando no hay coincidencias de palabra completa.
- `xbncd import --utc-offset` e `import-logs` aceptan una zona horaria (`Europe/Madrid`) y aplican el horario de verano de cada día.
- DCC: si la conexión con la red usa IPv6, las ofertas anuncian la IPv4 pública del servidor, que entiende cualquier cliente.
- Las líneas que no son UTF-8 se decodifican como Windows-1252 en lugar de mostrar «�».
- El panel y los mensajes del servidor se escriben en inglés, con el español como traducción.
- Los canales guardados se listan en su orden de entrada en lugar de por orden alfabético.
- El flujo de publicación (`.github/workflows/release.yml`), que genera paquetes .deb y .rpm e imágenes de contenedor, solo se ejecuta cuando se lanza a mano: xBNC se publica como un .zip con el código y el programa ya compilado para x86_64.
- La página de acceso usa los colores de xBNC (amarillo y negro) en los temas claro y oscuro, con el logo de xBNC y una ventana IRC del canal `#xbnc`.
- Todos los canales de ejemplo del panel, la ayuda, los plugins y la documentación son `#xbnc` (y `#xbnc-dev` cuando hace falta un segundo).
- La documentación instala desde GitHub con `git clone` (el instalador compila el programa, porque el repositorio no incluye `bin/`), con el .zip de una versión como alternativa con el programa ya compilado; después de `git pull`, se actualiza con `scripts/update.sh --build`. Nuevo en la wiki: una guía paso a paso para principiantes y para qué sirve cada script de `scripts/`.
- La wiki ya no está dentro de la app: es un proyecto aparte (`xbnc-wiki`).
