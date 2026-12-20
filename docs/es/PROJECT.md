# Proyecto

*Parte de la documentación de xBNC 1.1.8. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Apoya el proyecto](#support)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.8, publicada el 18 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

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

- **GitHub construye las versiones a partir de la etiqueta** (`.github/workflows/release.yml`, con cada etiqueta `vX.Y.Z`): los programas para x86\_64 y ARM (glibc 2.28), el .zip, `SHA256SUMS` y una atestación de procedencia (`gh attestation verify xbnc-1.1.8.zip --repo x-bnc/xbnc`), firmados si está puesta la clave de las versiones. La misma etiqueta da siempre el mismo .zip.
- El .zip ya no trae los programas: `bin/SHA256SUMS` guarda sus sumas de comprobación, y el instalador y `update.sh` descargan de la versión el de la máquina y solo lo usan si coincide (se guarda en `/var/cache/xbnc`). En otras máquinas, o si no se puede descargar, lo compilan como antes.
- Las notas de la versión en GitHub están en inglés y en español y explican cómo instalar, cómo actualizar desde una versión anterior y cómo comprobar la descarga.
- `uninstall.sh` también quita el ayudante de actualización.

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
