# Proyecto

*Parte de la documentación de xBNC 1.1.7. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

- [Novedades](#changelog)
- [Hoja de ruta](#roadmap)
- [Cómo contribuir](#contributing)
- [Apoya el proyecto](#support)
- [Política de seguridad](#security-policy)
- [Licencia](#license)

<a id="changelog"></a>

## Novedades

xBNC 1.1.7, publicada el 16 de diciembre de 2026. Estas son las notas de esta versión, las mismas que en la versión de GitHub. El historial completo está en [CHANGELOG.es.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.es.md), y cada versión con su descarga en [Releases](https://github.com/x-bnc/xbnc/releases).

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
