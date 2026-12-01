# Proyecto

*Parte de la documentación de xBNC 1.1.0. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.0, publicada el 24 de noviembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

Recuperación de contraseña por correo, el servidor de correo desde el panel, avisos más finos (palabras clave, no molestar, WhatsApp), listas de bloqueo DNS, SASL SCRAM-SHA-256, entrada con certificados del cliente IRC y un chat del panel mejor. Actualizar desde la 1.0.0 no necesita nada especial: `update.sh` actualiza la base de datos y vuelve atrás solo si algo falla.

### Añadido

- Chat del panel: al pulsar en una persona del canal se abren sus opciones: mensaje privado y, para los operadores del canal, dar o quitar op y voz, expulsar, expulsar con un mensaje y expulsar y banear (primero se pide el motivo; el ban usa `!@host` cuando se conoce el host). Los halfops pueden dar voz, expulsar y banear. La lista de personas sigue los cambios de modo al momento y muestra todos los rangos (`@+`).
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

- Instalador y actualizaciones en un clon de git: `git pull && sudo ./scripts/update.sh` usa ahora el programa que corresponde al código. Una compilación local más antigua que el código se vuelve a compilar en vez de reutilizarse, y una compilación al día se prefiere a la que viene hecha en `bin/` cuando es más nueva.
- Un clon de git limpio y justo en una etiqueta de versión descarga el programa oficial de esa versión para la máquina (x86\_64 o ARM) en vez de compilarlo, tras comprobarlo con el `SHA256SUMS` de la versión y su número de versión. Un clon con cambios locales, en otro commit o de otro origen se compila como antes. La descarga se guarda en `/var/cache/xbnc`.
- `--reconfigure` mantiene los puertos actuales (un puerto, o los del panel e IRC) como valores por defecto de las preguntas, en vez de los de fábrica.
- El puerto IRC sin cifrar (`--plain-port`) se comprueba como los demás: si está en uso o coincide con otro puerto de xBNC, el instalador ofrece el siguiente libre (o desactivarlo) en vez de escribir una configuración que no arrancaría.
- El resumen final del instalador muestra la dirección de la red local solo cuando es privada, y la nota del router solo cuando la dirección es privada.
- El instalador y `update.sh` ya no usan un programa ya compilado de `bin/` que no sea de la versión que se instala (una carpeta de un `.zip` antiguo actualizada con git), así que una versión nueva nunca puede sustituirse por un programa más antiguo.
- Los avisos de actualización consultan el repositorio oficial (`x-bnc/xbnc`) cuando no hay ninguno configurado, así funcionan desde el principio.
- La descripción de la API en `/api/openapi.json` lleva siempre la versión en marcha y documenta todas las rutas nuevas.
- Esquema 14 de la base de datos (correo de recuperación, enlaces de recuperación e invitación, certificados de cliente); se actualiza solo, y `update.sh` restaura la base de datos anterior si la versión nueva no arranca.
- Desplazamiento del chat del panel: los mensajes nuevos ya no mueven la vista mientras lees los anteriores (un botón «Mensajes nuevos» te lleva abajo), solo se desplaza el cuadro de mensajes, cargar mensajes anteriores mantiene tu sitio, y los canales con miles de personas siguen fluidos.
- *Sistema* en Inicio: los medidores muestran la media de los últimos dos minutos, el pico y el total desde que arrancó xBNC, en vez de la última muestra de 2 segundos (que marcaba 0 casi siempre con poca actividad). Los mensajes se cuentan por minuto, los valores pequeños se ven como «\<1 B/s» en vez de 0, y el chat del panel cuenta como tráfico de cliente.

### Corregido

- Los cambios hechos desde el panel o la línea de comandos (la foto de perfil, los ajustes, las redes, los usuarios) se escriben en disco al momento (SQLite `synchronous=FULL`), así que no se pierden si la máquina se apaga enseguida, como una máquina virtual que se para desde su anfitrión. El historial de mensajes sigue escribiéndose por lotes, así que el rendimiento no cambia.
- La foto de perfil no salía justo después de entrar (volvía al recargar o al cambiar el idioma): la respuesta al entrar ya la incluye, como el resto de la sesión.
- Correos con acentos (textos en español): el asunto se codifica como pide el estándar (RFC 2047) y el texto va en UTF-8 base64, así que «sesión» ya no sale como «sesiÃ³n» en los programas de correo.
- PostgreSQL: mover por segunda vez la marca de leído de una conversación fallaba («column reference ts is ambiguous»), así que lo leído en un dispositivo no se guardaba para los demás. SQLite no estaba afectado.
- La CPU marcaba casi 0 con más de un panel abierto (cada uno reiniciaba la medida), y la memoria salía por debajo de la real en máquinas con páginas de más de 4 KiB, como la Raspberry Pi 5.

<a id="roadmap"></a>

## Hoja de ruta

Lo que viene, sin un orden fijo. Puede cambiar según lo que pida la gente: propón ideas o vota las que ya hay en las [issues](https://github.com/x-bnc/xbnc/issues).

- **Programa preparado para ARM** (Raspberry Pi, VPS ARM). Hoy el instalador lo compila en esas máquinas, y tarda más.
- **El catálogo oficial firmado de plugins activado**, para que los arreglos de plugins y los plugins nuevos lleguen a todos los servidores sin esperar a una nueva versión de xBNC.
- **Más canales de avisos**: ntfy, Gotify y Pushover.
- **Chat del panel**: vista previa de enlaces e imágenes (opcional, con límites de tamaño), el indicador de «escribiendo» y mensajes de varias líneas (IRCv3).
- **Proxy SOCKS5 y Tor** por red.
- **Copias de seguridad cifradas con contraseña**.
- **«Descargar mis datos» y «Borrar mi cuenta»** para cada usuario.
- **Más plugins oficiales**, elegidos según lo que pidan los usuarios.
- **Un canal IRC oficial** para la comunidad, que se anunciará aquí cuando abra.
- **Más idiomas** para el panel, los mensajes de IRC y esta wiki: cada uno es un fichero que cualquiera puede traducir ([Traducir xBNC](TRANSLATIONS.md#translations)).

Lo que ya está hecho está en [Novedades](#changelog).

<a id="contributing"></a>

## Cómo contribuir

xBNC es software libre y cualquier contribución ayuda: avisar de un fallo, una idea, una traducción, un plugin o código.

### Avisar de un problema

Abre una [issue](https://github.com/x-bnc/xbnc/issues/new/choose) e incluye la versión (`xbncd --version` o el pie del panel), qué hiciste, qué esperabas y qué pasó. Para problemas con una red, adjunta el informe de pruebas de *Tu cuenta*: tiene las capacidades y el estado del login de cada red, sin contraseñas ni mensajes. Los problemas de seguridad nunca se cuentan en público: mira la [política de seguridad](#security-policy).

### Proponer una idea

Abre una issue explicando qué quieres hacer y por qué. Hablarlo antes evita trabajo que luego no encaja.

### Código

```sh
cargo build
cargo test --all
cargo clippy --all-targets -- -D warnings
cargo fmt --all
```

- El código y los comentarios se escriben en inglés; los textos que ve la gente van a `locales/en.json` con su traducción al español en `locales/es.json`.
- Cada arreglo lleva una prueba que falla sin él, para que el problema no pueda volver.
- Una ruta nueva de la API se documenta en `docs/openapi.json` (una prueba lo comprueba).
- El panel se genera en `web/dist`, que se sube junto con los cambios del panel.

Los detalles están en [CONTRIBUTING.md](https://github.com/x-bnc/xbnc/blob/main/CONTRIBUTING.md).

### Traducciones y plugins

Una traducción es un fichero por idioma ([Traducir xBNC](TRANSLATIONS.md#translations)). Los plugins se escriben en C, Rust o cualquier lenguaje que compile a WebAssembly ([Escribir plugins](PLUGINS.md#plugin-development)).

<a id="security-policy"></a>

## Política de seguridad

### Versiones con arreglos de seguridad

| Versión | Arreglos |
| --- | --- |
| 1.0.x | Sí |
| 0.x | No: actualiza a la 1.0 |

### Cómo avisar de una vulnerabilidad

No abras una issue pública. Usa el aviso privado de GitHub: [Report a vulnerability](https://github.com/x-bnc/xbnc/security/advisories/new). Si no puedes usarlo, abre una issue pidiendo un contacto privado, sin ningún detalle del problema.

Si puedes, incluye la versión, la parte afectada (IRC, panel, API, plugins, instalador…), los pasos para reproducirlo y lo que podría conseguir quien lo aprovechara.

### Qué puedes esperar

- Una respuesta en 3 días como mucho.
- Una valoración en 7 días: si se confirma, su gravedad y un plan.
- Un arreglo publicado en 90 días como mucho, antes si es grave, manteniéndote informado.
- Mención en las notas de la versión, salvo que prefieras no aparecer.

Te pedimos que no publiques los detalles hasta que salga una versión corregida o pasen 90 días, lo que ocurra antes. El alcance es todo el repositorio: el servidor, el panel, la API, el SDK, los plugins oficiales y el instalador. Qué protege xBNC y cómo está en el [modelo de amenazas](THREAT_MODEL.md#threat-model).

<a id="license"></a>

## Licencia

xBNC es software libre con la [licencia Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0): puedes usarlo, estudiarlo, cambiarlo y compartirlo, también con fines comerciales.

- Conserva la licencia y los avisos de copyright cuando lo compartas, o una obra basada en él.
- Indica qué ficheros has cambiado.
- Se ofrece sin garantía.

xBNC está escrito desde cero y no incluye código de otros bouncers. Las bibliotecas que usa y sus licencias están en [THIRD\_PARTY\_LICENSES.md](https://github.com/x-bnc/xbnc/blob/main/THIRD_PARTY_LICENSES.md); el texto completo de la licencia está en [LICENSE](https://github.com/x-bnc/xbnc/blob/main/LICENSE).
