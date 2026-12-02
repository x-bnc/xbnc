# Proyecto

*Parte de la documentación de xBNC 1.1.1. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.1, publicada el 1 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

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
