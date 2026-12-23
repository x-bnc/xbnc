<a id="networks"></a>

# Redes

*Parte de la documentación de xBNC 1.1.10. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

### Ajustes de una red

En el panel, *Redes → (tu red) → Configuración*. También con la API (`PATCH /networks/{id}`) o la terminal.

| Ajuste | Qué es |
| --- | --- |
| Nombre corto | El que usas en el login (`alicia/ejemplo`). Cambiarlo no corta la conexión. |
| Servidor y puerto | Dirección de la red. Puerto 6697 con TLS por defecto. |
| TLS | Conexión cifrada con la red. El certificado del servidor se verifica siempre. |
| Nick | Tu nick en la red. Si está ocupado al conectar, xBNC añade «\_» y, con [Recuperar nick](MODULES.md#mod-keepnick), vuelve a él en cuanto queda libre. |
| Usuario (ident) y nombre real | Los campos de USER. Por defecto, el nick. |
| Contraseña de servidor | Se envía con PASS al conectar. Se guarda cifrada y no se vuelve a mostrar. |
| Cuenta y contraseña SASL | Identificación SASL: SCRAM-SHA-256 si la red lo ofrece (la contraseña nunca viaja), si no PLAIN. Para SASL EXTERNAL, usa un [certificado de cliente](MODULES.md#mod-cert). |
| Activa | Desactivada, xBNC no se conecta a esa red. |
| Comandos al conectar | Líneas que se envían tras conectar y antes de entrar en los canales (ver abajo). |
| Canales | Canales guardados, con su clave (cifrada). Un /join o /part desde el cliente se guarda solo. |
| Retención por canal | Cuánto se guarda el historial de un canal: lo del servidor, nada, para siempre o N días. |
| Servidores de reserva | Otros servidores de la misma red que xBNC prueba por turnos si falla el actual, cada uno con su puerto, TLS y contraseña. En *Configuración → Servidores*, donde también se puede reconectar a cualquiera, o con `/msg *status addserver` (ver [Comandos IRC](COMMANDS.md#commands)). |
| Certificados de confianza | Huellas SHA-256 de certificados de servidor que se aceptan aunque no validen (certificado propio o caducado). En *Configuración → Certificados de confianza*: *Leer certificado* muestra la huella del servidor y *Confiar en este certificado* acepta exactamente ese. O con `/msg *status addfingerprint`. |
| Dirección local (vhost) | La IP de este servidor con la que se conecta a la red, o un nombre que apunte a ella; vacío usa la dirección habitual. En *Configuración → Dirección local* (se comprueba antes de guardar y se muestra la dirección en uso), la de todas las redes de un usuario en *Usuarios → Editar*, o con `/msg *status setbindhost`. Solo administradores. Si con la familia de esa dirección (IPv4 o IPv6) no se llega al servidor, xBNC usa la otra familia, salvo que se apague ahí o con `/msg *status bindfallback off`. |
| Canales desactivados y orden | Un canal desactivado sigue guardado pero no se entra en él; el orden es el de entrada al conectar. En la pestaña *Canales*: el interruptor *Activo*, *Oculto en clientes* (sigue grabando, como con `detach`) y las flechas de *Orden*. O con `/msg *status disablechan`, `detach` y `movechan`. |
| Mover a otro usuario | Administradores: la red, sus canales y su historial pasan a otro usuario, que entra con el nuevo nombre. En *Configuración*, o con `/msg *status movenetwork`. |
| Tráfico en bruto | La pestaña *Tráfico en bruto* graba lo que se envían xBNC y el servidor, hasta 30 minutos o 2000 líneas, con las contraseñas ocultas. No se graba nada hasta pulsar Empezar a grabar; Parar y borrar lo olvida. |

### Comandos al conectar

Se escriben como en tu cliente, uno por línea (hasta 20 y 510 caracteres cada uno), y se guardan cifrados porque suelen llevar contraseñas. `$nick` se cambia por tu nick actual. Se admiten `/msg` (o `/privmsg`, `/query`), `/notice`, `/quote` (o `/raw`) y cualquier comando IRC con barra (`/mode`, `/away`…). Una línea sin barra se envía tal cual.

```
/mode $nick +x
/msg x@channels.ejemplo.org login TU_USUARIO TU_CLAVE
AWAY :Conectado desde xBNC
```

Para identificarte con X, NickServ, Q o AuthServ es mejor el módulo [Login en servicios](MODULES.md#mod-services): espera a que la red confirme el inicio de sesión antes de entrar en los canales y con X usa Login on Connect.

### X (CService)

Las redes con el servicio **X** a menudo no tienen SASL ni TLS. Activa [Login en servicios](MODULES.md#mod-services) con tu cuenta de X: con *Login on Connect* la cuenta viaja en la contraseña del servidor (`+x! cuenta contraseña`), así que tu IP real no llega a verse nunca y entras en los canales ya con tu host oculto.

```text
*** Tu host es ahora y2k.users.ejemplo.org
* y2k ha entrado en #xbnc
<*status> xBNC v1.1.10 - https://xbnc.org
```

- Con [Invitación y desbaneo](MODULES.md#mod-invite), si no puedes entrar en un canal tuyo, xBNC pide a X `INVITE` o `UNBAN`.
- [Ignorar](MODULES.md#mod-ignore) usa `SILENCE` donde la red lo tiene: los mensajes de quien ignoras ni siquiera llegan a xBNC.
- Algunas redes solo permiten nicks de 12 caracteres; el nick de ausente se recorta solo.
- Muchos canales hispanos usan Latin-1: xBNC lo entiende siempre, y con [Codificación](MODULES.md#mod-charset) puedes escribirles en Latin-1.
- Sin TLS, la contraseña de X viaja en claro hasta el servidor, igual que con cualquier cliente.

### NickServ con SASL (Atheme, Anope)

Identificación por **SASL**: pon tu cuenta y contraseña en la configuración de la red. También puedes usar un certificado ([Certificado de cliente](MODULES.md#mod-cert)) con SASL EXTERNAL: genera el certificado en el panel, conéctate identificado, escribe `/msg NickServ CERT ADD` y reconecta. Si tu nick está ocupado al conectar, [Login en servicios](MODULES.md#mod-services) con «Recuperar mi nick» envía `REGAIN` o `GHOST`, el que entiendan los servicios.

### NickServ sin SASL

Te identificas con `IDENTIFY cuenta contraseña` después de conectar. Elige NickServ en Login en servicios, o «Automático». ChanServ atiende las invitaciones y los desbaneos.

### Q

Servicio **Q** (`AUTH` a su dirección completa) y `+x`. Login en servicios lo hace por ti; la invitación y el desbaneo usan `INVITE` y `UNBANME`.

### AuthServ

Servicios srvx: `AUTH cuenta contraseña` después de conectar. Login en servicios lo envía a la dirección completa cuando la red lo pide.

### Redes sin servicios

Sin NickServ cualquiera podría ponerse ese nick. Por eso, en «Automático», xBNC **nunca envía tu contraseña de servicios** en estas redes y lo avisa en `*status` y en el registro. Algunas ofrecen SASL opcional: úsalo si lo hay. Para conservar op sin servicios, usa [Recuperar op al quedarte solo](MODULES.md#mod-autocycle).

### Huellas del certificado

Cada red pide su propia huella del certificado de cliente: SHA-1, SHA-256 o SHA-512. El panel muestra las tres.
