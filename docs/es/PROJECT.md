# Proyecto

*Parte de la documentación de xBNC 1.1.10. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Apoya el proyecto](#support)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.10, publicada el 23 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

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
