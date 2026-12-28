# Qué es xBNC

*Parte de la documentación de xBNC 1.1.12. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Qué es xBNC](#intro)
- [Cómo funciona](#how-it-works)

<a id="intro"></a>

## Qué es xBNC

xBNC es un **bouncer IRC**: un programa que se queda conectado a tus redes IRC las 24 horas, aunque cierres el cliente o apagues el ordenador. Cuando vuelves, te entrega lo que te perdiste, una sola vez en cada dispositivo.

Se instala en un servidor propio (un VPS, una Raspberry Pi, un ordenador de casa), se usa con tu cliente IRC de siempre y se configura entero desde un panel web, o desde IRC con `/msg *status`. Es un único programa escrito en Rust, con el panel incluido dentro.

<a id="persistent"></a>

### Persistente: sigue funcionando mientras no estás

- xBNC funciona en tu servidor como un servicio del sistema, no en tu ordenador. Cerrar el cliente IRC, apagar el ordenador o quedarte sin cobertura en el móvil no te saca de IRC: tu nick sigue en sus canales.
- Mientras no estás, guarda en su base de datos todos los mensajes de tus canales y conversaciones privadas, te marca como ausente, te identifica en los servicios de la red y ejecuta tus módulos y plugins.
- Cuando vuelves, cada dispositivo recibe lo que se perdió, con la hora original y sin repetir lo que ya vio.
- Si la red corta la conexión, xBNC se reconecta solo y vuelve a entrar en tus canales. Si el servidor se reinicia, systemd vuelve a arrancar xBNC y este se reconecta; si xBNC se para por un error, systemd lo reinicia. El historial está en disco, así que no se pierde nada de lo guardado.

- **24** módulos nativos configurables por red
- **18** plugins oficiales en WebAssembly
- **2+** idiomas: inglés y español incluidos, y cualquier otro con un fichero de traducción

### Qué incluye

- **Bouncer:** conexión permanente a varias redes por usuario, con TLS verificado, SASL SCRAM-SHA-256, PLAIN y EXTERNAL, reconexión automática con espera progresiva y protección anti-flood hacia el servidor.
- **Varios dispositivos a la vez:** lo que escribes en uno aparece en los demás, y cada uno lleva su propia cuenta de lo que ha leído.
- **Historial:** canales y privados con búsqueda de texto completo, filtros, exportación en TXT y JSON, retención general y por canal, y cuotas por usuario.
- **IRCv3 completo** con los servidores y con los clientes ([lista completa](IRCV3.md#ircv3)); los clientes clásicos ven el IRC de siempre.
- **Chat web** en el panel, vista de menciones y marcadores de lectura compartidos entre dispositivos.
- **Avisos** de menciones y privados por Telegram, WhatsApp, Discord, correo, una dirección web propia o notificaciones push del navegador y el móvil.
- **Conexión:** IPv4 e IPv6, tu propia dirección de salida (vhost) por red o por usuario con la otra familia cuando con ella no se llega al servidor, todas las direcciones de un servidor probadas por turno, tu propio ident, y DCC a través de xBNC sin revelar tu IP.
- **24 módulos** (login en servicios, ausente automático, op automático, cifrado FiSH, canales desacoplados, tareas programadas…) y **18 plugins** ya instalados (trivial, encuestas, recordatorios, el tiempo…).
- **Multiusuario:** cinco roles, cuotas, suspensión, auditoría, verificación en dos pasos, passkeys, OpenID Connect y LDAP.
- **Datos:** SQLite o PostgreSQL, alta disponibilidad activo/en espera, copias de seguridad desde el panel o la terminal, migración desde otro bouncer.
- **Administración:** panel web, API REST con tokens, WebSocket, métricas para Prometheus con panel de Grafana, alertas por panel, IRC y webhook.
- **Seguridad:** [listas de bloqueo RBL / DNSBL](USERS_AND_SECURITY.md#security), bloqueo de ataques de contraseña por dirección (IPv6 por /64) y por cuenta, entrada con certificados de cliente IRC, Argon2id, credenciales cifradas, CSRF, CSP, servicio sin privilegios, plugins aislados y *fuzzing* continuo.
- **Actualizaciones:** versiones construidas por GitHub con sumas, firma y atestación de procedencia, aviso cuando sale una versión nueva y actualizar con un clic desde el panel.

> **Versión 1.1.12, estable.** Cada versión se prueba en redes reales antes de publicarla. Qué se ha probado y cómo avisar de un problema: [Probado en redes reales](TESTING.md#beta).

<a id="how-it-works"></a>

## Cómo funciona

```text
Tus dispositivos                      xBNC                          Redes IRC

Portátil · HexChat  ──┐      ┌─────────────────────┐       ┌──▶ irc.ejemplo.org
Móvil    · Goguma   ──┼─────▶│ siempre conectado   │───────┼──▶ irc.ejemplo.net
Navegador · panel   ──┘      │ historial por equipo│       ├──▶ irc.ejemplo.com
(apagado: no se pierde nada) │ módulos y plugins   │       └──▶ …
                             │ panel web y API     │
                             └─────────────────────┘
        TLS · usuario/red@dispositivo           TLS · SASL · servicios
```

Tu cliente IRC ya no se conecta a la red, sino a xBNC. xBNC mantiene **una conexión por red** que no se corta cuando cierras el cliente, y se presenta ante cada dispositivo como si fuera el servidor de esa red.

1. **Te conectas** con la contraseña de servidor `usuario/red@dispositivo:contraseña`. El nombre del dispositivo (`@portatil`, `@movil`) es opcional, pero permite que cada uno lleve su propia cuenta de lo que ha leído.
2. **xBNC te pone al día**: entra contigo en tus canales, te envía el tema y la lista de usuarios, y reproduce los mensajes que llegaron desde tu última conexión en ese dispositivo, sin repetir lo que ya viste.
3. **Mientras no estás**, xBNC sigue en los canales, guarda el historial, responde a CTCP, te marca como ausente y ejecuta tus módulos y plugins.
4. **Todos tus dispositivos están sincronizados**: lo que escribes en el móvil aparece en el portátil, y los marcadores de lectura se comparten.

### Qué recibes al conectar

1. La bienvenida de la propia red, igual que con una conexión directa: el nombre y la versión del servidor (001 a 004), sus parámetros (ISUPPORT) y su recuento de usuarios (LUSERS).
2. El MOTD de la red (salvo que actives [Ocultar el MOTD](MODULES.md#mod-block_motd)) y tus modos de usuario, seguidos de un aviso de `*status` con el nombre y la versión de xBNC.
3. Los canales en los que estás, con su tema y su lista de usuarios.
4. Los mensajes que este dispositivo no ha visto. Si el cliente no admite `server-time`, cada mensaje lleva delante la fecha y la hora entre corchetes.
5. Si te perdiste privados o menciones, un resumen de `*status` (módulo [Ausente automático](MODULES.md#mod-away)).
6. Si la red está desconectada, un aviso de `*status` con el motivo.
7. El mensaje del día de este servidor, si un superadministrador lo ha puesto (`/msg *status setmotd`).

### Compatibilidad con los clientes IRC

xBNC se presenta a cada cliente como el servidor de la red, siguiendo la [documentación moderna de IRC](https://modern.ircdocs.horse/), así que funciona con cualquier cliente IRC. Cada cliente recibe solo las capacidades IRCv3 que pidió: lo que no pidió se convierte a la forma clásica o no se envía, como hace un servidor.

| Cliente | Comprobado a través de xBNC |
| --- | --- |
| mIRC | `$server` y la versión del servidor (002 y 004) son los de la red, la medida del lag (PING y PONG) y sus avisos de «escribiendo» (`TAGMSG`) nunca reciben `421 Unknown command`. mIRC solo funciona en Windows: la prueba envía exactamente lo que envía él. |
| irssi | Entrada, canales con su tema y sus usuarios, mensajes en los dos sentidos y ninguna respuesta de error. |
| WeeChat | Lo mismo, con todas las capacidades que pide (`message-tags`, `echo-message`, `batch`, `userhost-in-names`…). |
| HexChat | Lo mismo, con su entrada por contraseña de servidor. |
| EPIC5 (la familia de BitchX) | Lo mismo, con el usuario en el nombre de usuario y solo la contraseña (`USER usuario/red@dispositivo`, `PASS contraseña`), para los clientes cuya línea de servidor usa `:` como separador. |

Los demás clientes (Textual, KVIrc, Konversation, Quassel, Goguma, The Lounge…) no forman parte de estas pruebas, pero siguen el mismo estándar. Sobre las capacidades:

| Capacidad | Qué hace xBNC |
| --- | --- |
| `server-time` | La hora de cada mensaje, también en la reproducción. Sin ella, los mensajes reproducidos llevan delante la fecha y la hora entre corchetes. |
| `message-tags` | Las etiquetas de los mensajes. Las etiquetas de cliente (como `+draft/reply`) llegan a la red con `PRIVMSG`, `NOTICE` y `TAGMSG` («escribiendo», reacciones) si la red tiene `message-tags`, y los otros clientes del usuario las ven; en redes sin ella, un `TAGMSG` se descarta sin avisar. Más de 4094 bytes de etiquetas se rechazan con `417`. Los clientes sin `message-tags` nunca reciben `TAGMSG`. |
| `echo-message` | El cliente recibe de vuelta lo que envió, con la hora y el identificador del mensaje. |
| `batch`, `draft/chathistory`, `draft/event-playback` | El historial llega por lotes cuando se pide, desde el historial de xBNC. |
| `multi-prefix`, `userhost-in-names` | Todos los prefijos y `nick!usuario@host` en la lista de usuarios; sin ellas, solo el prefijo más alto y el nick. |
| `extended-join`, `away-notify`, `account-notify`, `account-tag`, `chghost`, `invite-notify`, `setname` | Solo para los clientes que pidieron cada una; los demás reciben los mensajes clásicos. |
| `sasl` | Entrada con SASL PLAIN, o con un certificado de cliente (EXTERNAL) cuando el cliente presenta uno, en lugar de la contraseña de servidor. |
| `draft/read-marker` | Marcas de leído compartidas entre los dispositivos del usuario; la de cada canal llega con su JOIN. |
| `soju.im/bouncer-networks` | Clientes que listan y eligen las redes ellos mismos (Goguma, gamja). |

Probado con los servidores Ergo, InspIRCd, UnrealIRCd, Solanum, ircu (Undernet, sin CAP), Hybrid, ngIRCd y miniircd (ver [Entorno de pruebas](TESTING.md#test-environment)).

### Historial sin duplicados

- Cada dispositivo (el `@nombre` del login, o `default` si no pones ninguno) tiene un cursor por red: el último mensaje que se le entregó. Dos conexiones con el mismo nombre comparten cursor.
- Al conectar recibe los mensajes posteriores a su cursor, hasta `playback_max` (1000 por defecto). Un dispositivo nuevo recibe los `new_client_playback` más recientes (100 por defecto).
- Los cursores se guardan al desconectar y cada 5 segundos, y nunca retroceden. Si el proceso se corta de golpe, como mucho se repiten unos segundos.
- Los clientes con `draft/chathistory` no reciben reproducción automática: piden lo que necesitan con `CHATHISTORY` (hasta `chathistory_max`, 500 por defecto).

### Conexión con cada red

- Estados: desconectada, registrándose y conectada. Durante el registro se negocian las capacidades IRCv3, SASL y el nick (con alternativa si está ocupado).
- Tiempo máximo de registro: 60 segundos. Si el servidor calla 90 segundos se le envía PING, y a los 180 se da la conexión por perdida.
- Reconexión automática con espera progresiva de 5 segundos a 5 minutos, con una variación aleatoria del ±20 % para que miles de redes no vuelvan en el mismo segundo. Si la red avisa de que reconectas demasiado rápido, xBNC espera al menos 2 minutos.
- La salida hacia el servidor pasa por un control de ritmo (ráfaga de 9 líneas y después 2 por segundo) para que la red no te expulse por flood.
- El certificado TLS del servidor se verifica siempre con los certificados raíz del sistema. Para una red con certificado propio o caducado se puede confiar en ese certificado concreto por su huella SHA-256 (`/msg *status addfingerprint`); no existe opción para desactivar la verificación.
- Cada red puede tener servidores de reserva (`/msg *status addserver`). Si la conexión a un servidor falla, xBNC prueba el siguiente al segundo; tras recorrer la lista entera vuelve a la espera progresiva. Si un servidor ya conectado corta la conexión, xBNC vuelve primero a ese mismo servidor.
- La dirección local de salida (vhost) se puede fijar por red o por usuario (`/msg *status setbindhost`, solo administradores).
- Solo los administradores pueden conectar una red o un servidor de reserva a esta máquina o a su red local (por ejemplo `127.0.0.1` o `192.168.1.10`); los demás usuarios reciben «dirección interna». Para permitirlo a todos, por ejemplo con un servidor IRC en la misma máquina, pon `private_networks = true` en `[limits]`.
- Si una línea no es UTF-8 se interpreta como Windows-1252, así que las tildes de los clientes antiguos se ven bien.

### Usuarios virtuales

xBNC añade «usuarios» que empiezan por `*`. No existen en la red: son la forma de hablar con xBNC desde cualquier cliente. `*status`, `*notes`, `*watch`, `*crypt`, `*ignore` y uno por cada plugin (`*trivia`, `*remind`…). Ver [Comandos IRC](COMMANDS.md#commands).
