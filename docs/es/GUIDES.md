<a id="guides"></a>

# Guías para principiantes

*Parte de la documentación de xBNC 1.1.3. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

Guías cortas de lo que más se pregunta, en el orden que funciona. Cada una lleva pocos minutos.

### Avisos en el móvil

1. Abre *Tu cuenta → Avisos* y marca **Activar avisos**.
2. **iPhone**: abre el panel en Safari, pulsa Compartir → **Añadir a pantalla de inicio**, abre el panel desde ese icono y pulsa **Activar en este dispositivo**. Sin este paso el iPhone no permite avisos.
3. **Android u ordenador**: abre el panel en Chrome, Edge o Firefox y pulsa **Activar en este dispositivo**.
4. **Telegram**: habla con @BotFather, envía `/newbot` y copia el token. Escribe cualquier cosa a tu bot nuevo, pide tu id de chat a @userinfobot y pon los dos en el panel.
5. **WhatsApp**: crea una app en developers.facebook.com, añade WhatsApp y copia el token de acceso y el ID del número de teléfono. Pon tu número con el prefijo del país (por ejemplo 34600111222).
6. Guarda y pulsa **Enviar un aviso de prueba**.

| No llega ningún aviso | Qué hacer |
| --- | --- |
| Estás conectado | Con «Solo cuando no tengo ningún cliente conectado» no llega nada mientras haya un cliente IRC o el chat del panel abiertos. Ciérralos o desmárcalo. |
| No molestar | Revisa las horas: van en la zona horaria de *Tu cuenta*. |
| La conversación está silenciada | Mira la lista Silenciados en *Avisos*, o la campana del chat. |
| Push en el iPhone | El panel tiene que abrirse desde el icono de la pantalla de inicio y por https. |
| Correo | Tiene que haber servidor de correo: pídeselo al administrador o usa el tuyo. |
| WhatsApp solo funciona a veces | Pasadas 24 horas desde tu último mensaje a ese número, WhatsApp solo entrega plantillas aprobadas. |

### Identificarse con SASL (cuenta y contraseña)

1. Registra antes tu nick en la red (por ejemplo `/msg NickServ REGISTER contraseña correo`).
2. En *Redes → tu red → Configuración*, marca **Identificarme con SASL** y pon la cuenta y la contraseña.
3. Guarda y reconecta. La pestaña Resumen muestra la red como identificada.

Si la red ofrece SCRAM-SHA-256, xBNC lo usa solo, así la contraseña nunca viaja; si no, usa PLAIN sobre TLS.

### Identificarse con certificado (CertFP y SASL EXTERNAL)

En una red con NickServ, en este orden:

1. Conecta una vez identificado con SASL (guía anterior).
2. *Módulos → Certificado de cliente (CertFP)*: actívalo y **desmarca** de momento «Usar SASL EXTERNAL si la red lo ofrece».
3. Pulsa **Generar certificado** y reconecta la red.
4. En el chat o en tu cliente: `/msg NickServ CERT ADD` y luego `/msg NickServ CERT LIST` para comprobarlo.
5. Marca «Usar SASL EXTERNAL si la red lo ofrece» y reconecta.

Cada red pide su propia huella (SHA-1, SHA-256 o SHA-512). El módulo muestra las tres.

### Entrar desde tu cliente IRC con certificado

Es la otra dirección: tu cliente entra en xBNC sin contraseña.

1. Crea un certificado en tu cliente (HexChat, irssi, WeeChat…) y saca su huella SHA-256, por ejemplo `openssl x509 -in client.pem -noout -fingerprint -sha256`.
2. En *Tu cuenta → Certificados del cliente IRC*, pega la huella, ponle un nombre y confirma con tu contraseña.
3. Conecta tu cliente al puerto TLS de xBNC con el usuario `alice/red` y sin contraseña (o con SASL EXTERNAL).

Solo funciona en un puerto TLS de IRC propio, no en el puerto compartido con el panel.

### Mensajes cifrados (FiSH)

FiSH oculta tus mensajes a los servidores de la red. No oculta quién habla con quién, y cualquiera con la clave puede leerlos.

1. Activa *Módulos → Cifrado de mensajes (FiSH)*.
2. Canal: `/msg *crypt setkey #xbnc cbc:una-clave-larga`. Todos en el canal necesitan la misma clave.
3. Privado: `/msg *crypt keyx bob` acuerda una clave con bob (DH1080).
4. `+p hola` envía un mensaje sin cifrar; `/msg *crypt list` y `delkey` gestionan las claves.

Usa FiSH en un solo sitio: en xBNC o en tu cliente, no en los dos (FiSHLiM de HexChat, por ejemplo, cifraría el mensaje otra vez). Si lo hace xBNC, el chat del panel y todos tus dispositivos ven los mensajes ya descifrados.

### DCC

Activa *Módulos → DCC a través de xBNC* y envía o acepta archivos como siempre desde tu cliente. La otra persona no ve tu IP. Detrás de un router, pon `public_ip` y los puertos de `[dcc]` en `xbnc.toml` y abre esos puertos.

### Enviar correo con Gmail

Gmail, como la mayoría de proveedores, no acepta tu contraseña normal desde otros programas: necesita una **contraseña de aplicación**.

1. En tu cuenta de Google, activa la **verificación en dos pasos** (Seguridad → Cómo inicias sesión en Google). Sin ella no aparecen las contraseñas de aplicación.
2. Abre `myaccount.google.com/apppasswords`, escribe un nombre (por ejemplo `xBNC`) y pulsa **Crear**.
3. Copia las 16 letras que te muestra. Google solo las enseña una vez.
4. En xBNC (*Ajustes → Correo (SMTP)*, o *Tu cuenta → Avisos* con tu propio servidor de correo): servidor `smtp.gmail.com`, STARTTLS en el puerto `587`, tu dirección de Gmail completa como usuario y como remitente, y las 16 letras como contraseña (con o sin espacios).
5. Pulsa **Enviar correo de prueba**.

| Proveedor | Servidor | Seguridad y puerto | Contraseña |
| --- | --- | --- | --- |
| Gmail | `smtp.gmail.com` | STARTTLS 587 (o TLS 465) | Contraseña de aplicación (necesita verificación en dos pasos) |
| Yahoo | `smtp.mail.yahoo.com` | TLS 465 | Contraseña de aplicación (Seguridad de la cuenta) |
| iCloud | `smtp.mail.me.com` | STARTTLS 587 | Contraseña específica de app (account.apple.com) |
| Outlook.com, Hotmail | — | — | Ya no aceptan contraseñas desde otros programas: usa otro proveedor. |

El panel muestra estas notas solo cuando escribes uno de estos servidores. Si la prueba falla con «Application-specific password required» o un mensaje parecido, estás usando tu contraseña normal en lugar de la de aplicación.

### Tu propio ident, sin la ~

Para que las redes muestren `luis@…` en lugar de `~luis@…` o `xbnc@…` (el administrador, una vez por servidor):

1. En el servidor, en la carpeta de xBNC: `sudo ./scripts/ident.sh`. Instala oidentd si falta y lo deja todo configurado.
2. Si tu proveedor tiene un firewall en su panel, abre allí el puerto TCP 113.
3. Cada usuario pone el ident que quiera en el panel: *Redes → la red → Conexión → Ident*.
4. Reconecta la red: `/msg *status jump`. Un `/whois` de tu nick muestra `luis@…`.

Más detalles en [Ident (oidentd)](INSTALL.md#install-ident).

### Has olvidado tu contraseña

1. El administrador pone un servidor de correo (*Ajustes → Correo (SMTP)*) y la dirección pública del panel (`public_url`).
2. Cada usuario añade un correo de recuperación en *Tu cuenta*, o el administrador lo pone al crear el usuario y le envía una invitación.
3. En la página de entrada, **¿Has olvidado tu contraseña?** envía un enlace válido 30 minutos (48 horas las invitaciones). Sirve una vez y cierra todas las sesiones.
