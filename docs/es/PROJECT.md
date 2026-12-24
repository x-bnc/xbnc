# Proyecto

*Parte de la documentación de xBNC 1.1.11. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Apoya el proyecto](#support)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.11, publicada el 24 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

Los clientes IRC y sus scripts ven la red como si estuvieran conectados a ella directamente: la bienvenida de la propia red, con el nombre y la versión reales del servidor, tal como la describe la documentación moderna de IRC (modern.ircdocs.horse).

### Corregido

- **Los clientes recibían la bienvenida de xBNC en lugar de la de la red** (001 a 004): el nombre del servidor era la dirección de xBNC y la versión era la de xBNC, así que los scripts que leen el servidor (`$server` en mIRC) o comprueban su software (por ejemplo `ircu2.*` o `snircd`) no funcionaban. Ahora un cliente que se conecta recibe el 001 a 004 de la propia red, su ISUPPORT, su recuento de usuarios (LUSERS) y su MOTD, todo con el nombre real del servidor, y después un aviso de `*status` con el nombre y la versión de xBNC. Antes de que la red se conecte por primera vez, se envía la bienvenida de xBNC como antes.
- **Tus modos de usuario** (por ejemplo `+ix`) se envían al conectarse un cliente (RPL\_UMODEIS 221) y siguen cada cambio.
- **Quién puso el tema y cuándo** (RPL\_TOPICWHOTIME 333) se envía con el tema al conectarse un cliente.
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

<a id="roadmap"></a>

## Hoja de ruta

Lo que viene, sin un orden fijo. Puede cambiar según lo que pida la gente: propón ideas o vota las que ya hay en las [issues](https://github.com/x-bnc/xbnc/issues).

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

<a id="support"></a>

## Apoya el proyecto

xBNC es software libre y seguirá siéndolo. Si te resulta útil, una donación ayuda a pagar los servidores de prueba y el tiempo que llevan las versiones nuevas, las revisiones de seguridad y esta wiki. Una sola vez o cada mes, cualquier cantidad ayuda: [dona con PayPal](https://www.paypal.com/donate/?hosted_button_id=F5QRSQMDFXL28).

Sin donar también se ayuda: avisando de errores, traduciendo, escribiendo plugins o contando a otros qué es xBNC ([Cómo contribuir](#contributing)).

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
