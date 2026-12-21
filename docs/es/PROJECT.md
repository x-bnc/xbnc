# Proyecto

*Parte de la documentación de xBNC 1.1.9. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Apoya el proyecto](#support)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.9, publicada el 21 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

Actualizar vuelve a ser rápido: el .zip de la versión trae los programas ya compilados, construidos por GitHub, como hasta la 1.1.7, así que instalar y actualizar nunca compilan en x86\_64 ni en ARM, también al descomprimir el .zip encima de la carpeta de una versión anterior. Además, las versiones se publican más rápido. Para actualizar desde la 1.1.8: *Ajustes → Actualizaciones → Actualizar ahora*, o `update.sh` como siempre.

### Corregido

- **Actualizar de la 1.1.7 a la 1.1.8 compilaba xBNC desde el código** (instalando Rust, lo que en una Raspberry Pi tarda muchísimo) cuando el .zip nuevo se descomprimía encima de la carpeta del anterior: `bin/` conservaba el programa de la 1.1.7, `update.sh` lo rechazaba con razón porque no coincidía con las sumas de la 1.1.8, y entonces compilaba en vez de descargar el correcto. Ahora el .zip vuelve a traer los programas, y si alguna vez `bin/` tiene uno que no coincide, se descarga el correcto de la versión y se comprueba, en vez de compilar.

### Cambiado

- El .zip de la versión trae en `bin/` los programas para x86\_64 y ARM (glibc 2.28), construidos por GitHub a partir de la etiqueta con atestación de procedencia, y sus sumas de comprobación, en `bin/SHA256SUMS`.
- El flujo de publicación construye los dos programas a la vez, instala `cargo-zigbuild` ya hecho (versiones y sumas fijas) y no vuelve a pasar las pruebas: solo publica una etiqueta cuyo commit pasó CI.
- CI también se ejecuta en las ramas `release/vX.Y.Z`: `xbnc-admin` sube allí primero una versión y la pasa a `main` solo cuando todas las comprobaciones pasan.
- Las órdenes para actualizar de las notas de la versión y del panel usan `unzip -o`, que sustituye los ficheros de la versión anterior sin preguntar.
- Pruebas: UnrealIRCd 6.2.8 y posteriores necesitan un puerto TLS y rechazan las claves de enmascarado con `cloak_none`, así que se actualizó la configuración de prueba; las pruebas de plugins ya no dependen de tener acceso a internet.

<a id="roadmap"></a>

## Hoja de ruta

Lo que viene, sin un orden fijo. Puede cambiar según lo que pida la gente: propón ideas o vota las que ya hay en las [issues](https://github.com/x-bnc/xbnc/issues).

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
