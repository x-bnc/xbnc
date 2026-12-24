<a id="security"></a>

# Usuarios, roles y seguridad

*Parte de la documentación de xBNC 1.1.11. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

### Roles

| Rol | Para quién |
| --- | --- |
| `superadmin` | Todo, incluidos los ajustes del sistema, los plugins, las copias de seguridad, las actualizaciones, la importación y gestionar otros administradores. |
| `admin` | Gestiona usuarios (salvo administradores y superadministradores), todas las redes y la seguridad; ve el sistema. |
| `moderator` | Ve los usuarios y la auditoría, y puede suspender y reactivar usuarios normales y limitados. |
| `user` | Gestiona sus propias redes, canales e historial. Es el rol por defecto. |
| `limited` | Usa redes que le prepara un administrador; gestiona canales e historial, pero no añade, edita ni borra redes. |

### Qué puede hacer cada rol

| Permiso | superadmin | admin | moderator | user | limited |
| --- | --- | --- | --- | --- | --- |
| Editar ajustes del sistema, instalar plugins, copias de seguridad, importar, actualizar | sí | — | — | — | — |
| Ver el sistema, gestionar usuarios, seguridad y todas las redes | sí | sí | — | — | — |
| Ver usuarios y auditoría, suspender usuarios | sí | sí | sí | — | — |
| Gestionar sus propias redes | sí | sí | sí | sí | — |
| Usar sus redes, canales, historial, chat, módulos y plugins | sí | sí | sí | sí | sí |

Un administrador solo gestiona roles por debajo del suyo; nadie puede cambiarse su propio rol ni elevarse, y siempre queda al menos un superadministrador. Los usuarios no ven las redes de otros (la API responde 404).

### Cuentas

- Nombres de usuario: de 1 a 32 caracteres `A-Z a-z 0-9 . _ -`, sin distinguir mayúsculas. Contraseñas: al menos 10 caracteres.
- Cuotas por usuario: redes (`max_networks`), dispositivos (`max_clients`) y espacio de historial en MB (`max_history_mb`). Vacío: lo general del servidor.
- Suspender una cuenta cierra su acceso y desconecta sus redes. Borrarla elimina también sus redes e historial.
- Cambiar o restablecer la contraseña cierra las demás sesiones del panel de esa cuenta.
- **Correo de recuperación**: cada usuario puede añadir uno en *Tu cuenta* (cambiarlo pide la contraseña), y los administradores pueden ponerlo al crear o editar un usuario y enviarle una **invitación** (un enlace válido 48 horas para elegir su propia contraseña). Con servidor de correo y `public_url`, la página de entrada ofrece «¿Has olvidado tu contraseña?»: un enlace válido 30 minutos que sirve una vez, la respuesta es la misma exista o no la cuenta, y se cierran todas las sesiones tras el cambio. Las cuentas cuya contraseña está en LDAP no se restablecen aquí.

### Formas de entrar al panel

- **Usuario y contraseña**, con **verificación en dos pasos** opcional (TOTP, RFC 6238, con QR) usando Google Authenticator, Aegis, 1Password u otra compatible. El secreto se guarda cifrado; un código incorrecto cuenta como intento fallido y cada código sirve una sola vez. Los clientes IRC siguen entrando solo con contraseña, porque el protocolo no admite un segundo paso; por eso, en una cuenta con verificación en dos pasos, los comandos de administración de `*status` por IRC necesitan entrar con un certificado de cliente (CertFP o SASL EXTERNAL). Solo con contraseña responden que se use el panel.
- **Passkeys** (WebAuthn): entrar con la huella, la cara o el PIN del dispositivo. Se añaden y se quitan en *Tu cuenta*.
- **OpenID Connect** (Google, Microsoft, Keycloak, Authentik…) y **LDAP**, si el administrador los configura en `xbnc.toml` (ver [Configuración](CONFIGURATION.md#configuration)). Una cuenta externa se vincula y desvincula en *Tu cuenta*. El correo del proveedor solo se usa cuando el proveedor lo marca como verificado, y una entrada externa nueva se vincula sola a una cuenta existente solo con `link_existing = true`, si el nombre de usuario coincide exactamente (no uno sacado del correo) y la cuenta es de usuario normal o limitado: los moderadores y administradores vinculan su cuenta externa ellos mismos desde *Tu cuenta*. Entrar a través del proveedor no pide el código de dos pasos de xBNC: el segundo paso es el del proveedor, así que exígelo allí para las cuentas con verificación en dos pasos.

### Medidas de seguridad

| Área | Medida |
| --- | --- |
| Contraseñas | Argon2id (m = 19 MiB, t = 2, p = 1). Un usuario que no existe cuesta lo mismo de comprobar, para no revelar qué cuentas existen. Como mucho un cálculo por CPU a la vez, para que una avalancha de intentos no agote la memoria. |
| Credenciales guardadas | Contraseñas SASL y de servidor, claves de canal, comandos al conectar, contraseñas de servicios, claves FiSH, secretos TOTP y claves de certificados, cifrados con XChaCha20-Poly1305. La clave está fuera de la base de datos (secret.key, permisos 0600 comprobados al arrancar). |
| TLS | rustls, solo TLS 1.2 y 1.3. Hacia las redes se verifica el certificado con el almacén del sistema, sin opción para desactivarlo. Un certificado de confianza (addfingerprint) solo acepta esa huella SHA-256 exacta, y se siguen comprobando las firmas del saludo TLS. |
| Texto plano | Prohibido en direcciones públicas salvo insecure = true explícito. El puerto sin TLS por defecto solo acepta la red local. |
| Fuerza bruta | Bloqueo de IP tras 5 fallos en 10 minutos durante 15 minutos (configurable), compartido entre IRC (PASS y SASL), el panel y los tokens de API. Las direcciones IPv6 cuentan por su bloque /64, así que cambiar de dirección dentro de él no vuelve a empezar. Cada cuenta tiene además su propio límite (10 veces el de la IP): los intentos desde muchas direcciones contra una cuenta también se detienen. Ese bloqueo solo se aplica a las direcciones que no han entrado en la cuenta en los últimos 30 días, así que nadie puede dejar fuera a su dueño fallando a propósito: sus dispositivos y sus certificados de cliente siguen entrando, y los intentos rechazados no cuentan contra la dirección. Los códigos de dos pasos incorrectos cuentan para la IP y para la cuenta, y además tienen un límite propio por cuenta (el doble del de la IP: 10 por defecto) que se aplica desde cualquier dirección, conocida o no; al superarlo, el paso del código queda cerrado para esa cuenta hasta que acabe el bloqueo, y el panel avisa a su dueño de que alguien puede conocer la contraseña. En una cuenta con verificación en dos pasos, un login por IRC con contraseña (donde no hay segundo paso) no borra los fallos de la dirección; un certificado de cliente sí. Quien comparte la IP del dueño (el mismo /64, el mismo NAT o el CGNAT del operador) cuenta como un dispositivo del dueño para el bloqueo de cuenta: solo le frena el límite por IP. Máximo 16 conexiones IRC sin autenticar por IP. |
| Direcciones internas | Una red, un servidor de reserva o una comprobación de certificado que apunte a esta máquina o a su red local (127.0.0.0/8, 10.0.0.0/8, 192.168.0.0/16, fe80::/10, fc00::/7…) solo se acepta a los administradores (por IRC, un administrador con verificación en dos pasos necesita además un certificado de cliente), para que el bouncer no sirva para llegar a servicios internos. Las direcciones que llevan dentro una IPv4 (NAT64, 6to4, Teredo, `::a.b.c.d`) se comprueban por esa dirección. Se comprueba al guardar (panel, API y `*status`) y otra vez al conectar, tras resolver el nombre. `[limits] private_networks = true` lo permite a todos, por ejemplo con un servidor IRC en la misma máquina. |
| Listas de bloqueo DNS (DNSBL) | Opcional, en *Seguridad → Listas de bloqueo (DNSBL)*: se rechazan las entradas desde direcciones que salen en DroneBL o las listas que elijas, en el panel (contraseña, passkey, OpenID Connect, tokens, enlaces de recuperación) y en IRC. Excepciones por CIDR, respuestas en caché (60 minutos por defecto) y un botón para comprobar una dirección. Si una lista no contesta en 3 segundos, la entrada sigue adelante. |
| Certificados del cliente IRC | Un cliente IRC puede entrar con un certificado TLS cuya huella SHA-256 esté en *Tu cuenta → Certificados del cliente IRC* (añadirlo pide la contraseña), con SASL EXTERNAL o sin contraseña. Solo en puertos TLS de IRC propios, nunca en el puerto compartido con el panel. |
| SASL hacia las redes | SCRAM-SHA-256 cuando la red lo ofrece (la contraseña nunca viaja y se comprueba la prueba del servidor), PLAIN sobre TLS si no, y EXTERNAL con certificado de cliente. |
| Avisos de entrada | Los usuarios pueden recibir aviso de las entradas desde direcciones nuevas, y los administradores también, por IRC y el webhook de alertas. |
| Registros | Nunca se registran contraseñas, AUTHENTICATE, OPER ni mensajes a servicios (NickServ IDENTIFY, X LOGIN, Q AUTH…), en ningún nivel ni en la captura en bruto de una red; tampoco comandos como IDENTIFY, LOGIN, REGISTER o VERIFY enviados solos o con los nombres cortos de los servicios (NS, CS…). |
| Entrada | Líneas limitadas a 8703 bytes; cualquier CR o LF dentro de una línea la corta, para impedir inyección de comandos; nicks, nombres y textos de módulos y plugins validados. |
| Recursos | Límites de conexiones totales, de clientes y redes por usuario; colas acotadas por cliente y hacia el servidor; tiempo máximo de registro. |
| SQL | Todas las consultas usan parámetros enlazados. |
| Privilegios | El servicio corre como xbnc sin privilegios, con aislamiento de systemd. En Docker: usuario sin privilegios, solo lectura, sin capacidades. |
| Panel: sesiones | Token aleatorio de 256 bits en cookie HttpOnly, SameSite=Strict y Secure; en la base de datos solo su SHA-256. Caducidad deslizante (12 h por defecto). |
| Panel: CSRF y origen | Token CSRF obligatorio en toda petición que cambia algo; peticiones y WebSockets con Origin de otro sitio rechazados. |
| Panel: cabeceras | CSP estricta sin scripts externos ni en línea, X-Frame-Options: DENY, nosniff, Referrer-Policy: no-referrer, HSTS con TLS y Cache-Control: no-store en la API. |
| Panel: abuso | 20 peticiones por segundo por IP, cuerpos de hasta 256 KB (4 MB para plugins), 64 conexiones por IP y 4 096 en total, cierre tras 2 minutos sin tráfico y 10 s para el saludo TLS. Con trust\_proxy se usa la IP real detrás de Nginx. |
| Primer acceso | La primera cuenta solo se crea con un código de un solo uso que el servicio escribe en su registro y en un fichero privado (0600) de su carpeta de datos, que sudo xbncd setup-code muestra. |
| Secretos en la API | Las contraseñas nunca se devuelven; solo se indica si existen. |
| Tokens de API | 256 bits con prefijo xbnc\_; solo se guarda su SHA-256. Alcance, caducidad, último uso e IP visibles, revocación inmediata. |
| Módulos | Compilados dentro del programa: no se carga código externo. Op automático: \*!\*@\* se rechaza; con clave, desafío aleatorio respondido con HMAC-SHA256 y comparado en tiempo constante. |
| Registros en ficheros | Rutas construidas solo con nombres saneados (un canal no puede salir de su carpeta), carpetas 0700 y ficheros 0600. |
| Plugins | WebAssembly en el intérprete Wasmi, con combustible (CPU) por evento, 16 MB de memoria, sin acceso a ficheros ni red propia. Acciones comprobadas contra los permisos. Solo un superadministrador instala, viendo la huella SHA-256; un fichero que cambia tras instalarse no se carga. Cinco fallos seguidos lo detienen. |
| DCC | Las ofertas de IRC no pueden hacer que xBNC se conecte a redes internas ni a puertos por debajo de 1024 (salvo permiso). En tus envíos solo se conecta de vuelta a la IP de tu dispositivo. Cada puerto acepta una sola conexión, con tiempo de espera, límite de tamaño y cierre por inactividad. |
| Login en servicios | En redes sin NickServ el modo automático nunca envía la contraseña. |
| Traducciones | Los ficheros de idioma son datos, no código: un texto de IRC con saltos de línea o caracteres de control, o con marcadores distintos de los del inglés, se ignora. Ficheros de 2 MB como máximo y 100 idiomas. |
| FiSH | El intercambio de claves admite 5 peticiones por minuto y 100 claves por sesión; el texto descifrado no puede romper líneas. |
| Webhooks | Solo http(s), sin usuario en la URL ni caracteres de control, certificado verificado, sin seguir redirecciones, 10 s como máximo. |
| Importación | Solo un superadministrador; nunca concede ese rol; la vista previa no devuelve secretos. |
| Auditoría | Cada acción del panel, de IRC y de la terminal queda registrada con fecha, autor y detalle (Seguridad → Auditoría, o xbncd audit). |
| Fuzzing | Parser IRC, DCC, importador, búsqueda, manifiestos y ejecución de plugins, cada semana en el CI con los fallos anteriores como regresiones. |

<a id="dnsbl"></a>

### Listas de bloqueo (RBL / DNSBL)

Una lista de bloqueo DNS (también llamada RBL o DNSBL) es una lista pública de direcciones conocidas por ataques, bots, proxies abiertos o spam. Si la activas, xBNC rechaza las entradas desde las direcciones de las listas que elijas, antes de comprobar ninguna contraseña: en el panel (contraseña, passkey, OpenID Connect, tokens de API y enlaces de recuperación) y en IRC. Viene desactivada.

1. En el panel, *Seguridad → Listas de bloqueo (DNSBL)* (administradores), actívala.
2. Elige las listas: DroneBL (`dnsbl.dronebl.org`) viene puesta, y puedes añadir hasta 20, una zona por línea. Una lista que contesta con varios códigos se puede limitar a algunos: `rbl.ejemplo.org=127.0.0.3,127.0.0.5` solo bloquea esas respuestas.
3. Añade las excepciones, direcciones o redes que nunca se consultan (hasta 500): `203.0.113.7`, `198.51.100.0/24`, `2001:db8::/32`. Las direcciones locales y privadas nunca se consultan.
4. Guarda. El botón **Comprobar una dirección** dice si una dirección está en alguna lista, y en cuál.

Cada respuesta se recuerda 60 minutos (de 1 a 1.440), para no preguntar a las listas en cada entrada. Si una lista no contesta en 3 segundos, la entrada sigue adelante: una lista caída nunca deja fuera a tus usuarios. Las entradas rechazadas aparecen en *Seguridad → Intentos de acceso*, con el motivo «DNS blocklist».

<a id="password-attacks"></a>

### Protección contra ataques de contraseña

Siempre está activa y no hay que configurar nada: xBNC cuenta los intentos fallidos y bloquea a quien insiste.

- **Por dirección:** 5 fallos en 10 minutos bloquean la dirección durante 15 minutos, en IRC (PASS y SASL), en el panel y con tokens de API a la vez. Las direcciones IPv6 cuentan por su bloque /64, así que cambiar de dirección dentro de él no vuelve a empezar. Los números se cambian en *Ajustes → Protección del acceso*.
- **Por cuenta:** muchos fallos contra una cuenta desde muchas direcciones también se detienen, pero solo para las direcciones que no han entrado en esa cuenta en los últimos 30 días: nadie puede dejar fuera a su dueño fallando a propósito.
- **Códigos de dos pasos:** los códigos incorrectos tienen su propio límite por cuenta; al superarlo, el paso del código se cierra hasta que acaba el bloqueo, y el panel avisa al dueño de que alguien puede conocer la contraseña.
- **Conexiones:** como mucho 16 conexiones IRC sin identificarse por dirección.

Todos los detalles están en la tabla de arriba (fila Fuerza bruta), y las direcciones bloqueadas aparecen en *Seguridad → IPs bloqueadas*, donde se pueden desbloquear.

### Recomendaciones

- Usa un certificado real (Let's Encrypt) y no publiques puertos en texto plano.
- Guarda las copias de seguridad cifradas: contienen la clave secreta.
- Todas las conexiones a las redes salen de la IP del servidor: si un usuario abusa en una red, la IP del servidor puede acabar bloqueada.
- Activa la verificación en dos pasos o una passkey en las cuentas de administración.

Para avisar de una vulnerabilidad, sigue `SECURITY.md`: no la publiques; usa el aviso privado del repositorio. Respuesta en 3 días como máximo, evaluación en 7 y corrección en 90 como mucho. El modelo de amenazas completo está en [Modelo de amenazas](THREAT_MODEL.md#threat-model).
