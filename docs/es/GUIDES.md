<a id="guides"></a>

# Guías para principiantes

*Parte de la documentación de xBNC 1.1.10. El mismo contenido, con buscador, está publicado como la wiki de xBNC, una web aparte. Estos ficheros se generan a partir de la wiki; para cambiarlos, cambia la wiki.*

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

<a id="guide-certificate"></a>

### Certificado verificado: de la IP a un dominio

Si instalaste con la IP del servidor, el panel y el IRC usan un certificado hecho por el propio xBNC, y los navegadores y clientes avisan. Con un dominio tienes un certificado gratuito de Let's Encrypt con el candado, en todos los puertos (también el 8443 del panel y el 6697 del IRC): el certificado es para el dominio, no para un puerto.

1. Haz que el dominio apunte al servidor: en el DNS de tu dominio, un registro **A** (y **AAAA** si tiene IPv6), por ejemplo `bnc.example.org`, con la IP del servidor. Compruébalo: `dig +short bnc.example.org` responde la IP.
2. Elige cómo comprueba Let's Encrypt que el dominio es tuyo:
  - **Puerto 80** (lo más sencillo): tiene que estar abierto en el firewall, también en el del panel de tu proveedor. No puede usarlo nada más; si hay Nginx, el instalador responde a través de él.
  - **DNS**, sin el puerto 80: con Cloudflare, DigitalOcean, OVH, Linode o tu propio servidor DNS (rfc2136) y un token de API en un archivo que solo pueda leer root.
3. En la carpeta de xBNC, vuelve a ejecutar el instalador con el dominio. Se conservan usuarios, redes e historial, y se guarda una copia de la configuración:
   ```sh
   # Puerto 80
   sudo ./scripts/install.sh --reconfigure --domain bnc.example.org --letsencrypt tu@example.org

   # DNS (Cloudflare; el archivo tiene una línea: dns_cloudflare_api_token = TOKEN)
   sudo ./scripts/install.sh --reconfigure --domain bnc.example.org --letsencrypt tu@example.org \
     --dns cloudflare --dns-credentials /root/cloudflare.ini
   ```
4. Abre `https://bnc.example.org:8443`: ya tiene el candado. En los clientes IRC, conecta a `bnc.example.org` con TLS, sin aviso de certificado.
5. Comprueba la renovación automática: `sudo certbot renew --dry-run`. Cada renovación copia el certificado nuevo a xBNC y lo reinicia.

**Cualquier otro proveedor de DNS, a mano.** No se renueva solo: repítelo cada 3 meses.

```sh
sudo certbot certonly --manual --preferred-challenges dns -d bnc.example.org -m tu@example.org --agree-tos
# Crea el registro TXT que te muestra (_acme-challenge.bnc.example.org), espera unos minutos y pulsa Enter. Después:
sudo install -m 0644 -o root -g xbnc /etc/letsencrypt/live/bnc.example.org/fullchain.pem /etc/xbnc/tls/fullchain.pem
sudo install -m 0640 -o root -g xbnc /etc/letsencrypt/live/bnc.example.org/privkey.pem /etc/xbnc/tls/privkey.pem
sudo systemctl restart xbnc
```

Si lo haces a mano, pon también la dirección del panel en `/etc/xbnc/xbnc.toml`, en `[web]`: `public_url = "https://bnc.example.org:8443"` (una instalación hecha con la IP no tiene esa línea; `--reconfigure --domain` la añade). Es la dirección de los enlaces de los correos (cambio de contraseña, invitaciones) y la que muestra el panel.

<a id="guide-vhost"></a>

### Tu propio host (vhost) con DNS inverso

Lo que IRC muestra después de la `@` (`luis@bnc.example.org`) no lo pone xBNC ni tu cliente: el servidor IRC toma la IP de la que llega la conexión y pregunta su DNS inverso (PTR). Ningún bouncer puede poner el host que quiera.

1. Elige un nombre de tu dominio que apunte a la IP del servidor (un registro A), por ejemplo `bnc.example.org`. No uses un nombre que apunte a otro sitio (como una web en otro hosting): la red comprueba que el nombre lleva de vuelta a la IP, y si no, muestra la IP.
2. En el panel de tu proveedor del servidor, busca **DNS inverso**, **rDNS** o **PTR** (suele estar en red o IPs) y pon ese nombre a la IP. Algunos proveedores lo hacen por ticket de soporte.
3. Compruébalo desde tu ordenador: `dig +short bnc.example.org` da la IP y `dig +short -x IP` da `bnc.example.org.` Los dos tienen que coincidir.
4. Reconecta: `/msg *status jump`.

- **Una IP, un nombre.** Todo lo que conecte desde esa IP sale con el mismo nombre. Si el servidor envía correo propio, los servidores de correo también comprueban ese nombre.
- **Varias IPs** (IPv4 adicionales o IPv6, cada una con su PTR): un administrador elige cuál usa cada red con `/msg *status setbindhost IP`, o para todas las redes del usuario con `setuserbindhost`. También vale el nombre: `/msg *status setbindhost bnc.example.org` usa la dirección de este servidor a la que apunta el nombre (se resuelve en cada conexión). En el panel: *Redes → (red) → Configuración → Dirección local*. El nombre solo no cambia el host: los demás ven el PTR de esa dirección.
- **Con varias IPs, cada pareja tiene que coincidir en los dos sentidos.** El PTR de cada IP da un nombre, y ese nombre apunta (A o AAAA) a esa misma IP. Un error habitual es cruzarlos: el PTR de `2001:db8::2` dice `bnc.example.org` pero `bnc.example.org` apunta a `2001:db8::1`. Entonces la red muestra la IP. Comprueba cada IP con `dig +short -x IP` y cada nombre con `dig +short AAAA nombre` (o `A`).
- **El vhost de la red** (`HostServ`, el `+x` de X o Q…) lo da cada red y tapa el host real. Se pueden usar los dos a la vez.

<a id="guide-ipv6"></a>

### IPv6: clientes y redes por IPv6

Si tu servidor tiene una dirección IPv6, xBNC puede usarla en los dos sentidos: tus clientes IRC y el panel pueden llegar a xBNC por IPv6, y xBNC puede conectar a las redes por IPv6 con su propio nombre. Los ejemplos usan `bnc.example.org` y `2001:db8::1`: pon tu nombre y tu dirección.

1. **xBNC escucha en IPv6.** En `/etc/xbnc/xbnc.toml`, cambia `0.0.0.0` por `[::]` en el `address` de `[[listen]]` y de `[web]`, por ejemplo `address = "[::]:6697"`. En Linux, `[::]` acepta IPv4 e IPv6 a la vez (comprueba que `sysctl net.ipv6.bindv6only` dice `0`, lo normal). Reinicia: `sudo systemctl restart xbnc`, y compruébalo con `ss -ltn | grep 6697`, que muestra `[::]:6697`.
2. **El nombre que usan los clientes tiene un registro AAAA.** En el DNS de tu dominio, añade un registro **AAAA** a `bnc.example.org` con la dirección IPv6, junto a su registro A. Compruébalo: `dig +short AAAA bnc.example.org` responde `2001:db8::1`. Si Nginx sirve el panel (instalación con dominio), ya escucha en IPv6 (`listen [::]:443`); con otro servidor web, haz que escuche también en IPv6, o los clientes que prefieren IPv6 no podrán abrir el panel.
3. **Los cortafuegos dejan pasar IPv6.** ufw abre IPv6 junto con IPv4 cuando `/etc/default/ufw` tiene `IPV6=yes` (lo normal). El cortafuegos de tu proveedor suele tener reglas IPv6 aparte: abre ahí los mismos puertos (IRC, panel y 113).
4. **Prueba desde tu ordenador**, si tiene IPv6: `nc -6 -vz bnc.example.org 6697` dice *succeeded*. *Connection refused* significa que xBNC no escucha en IPv6 (paso 1); sin respuesta, un cortafuegos (paso 3).
5. **Tu propio host por IPv6 (PTR).** Para que salga un nombre en vez de la dirección cuando xBNC conecta a una red por IPv6, pon el DNS inverso de la dirección IPv6 en el panel de tu proveedor, como en [la guía del vhost](#guide-vhost): `dig +short -x 2001:db8::1` responde `bnc.example.org.` y ese nombre tiene el registro AAAA del paso 2. Después elige esa dirección para la red: `/msg *status setbindhost 2001:db8::1` (o `setuserbindhost` para todas las redes de un usuario), y `/msg *status jump`. En el panel: *Configuración → Dirección local*.
6. **Ident por IPv6.** La red pregunta el ident en la dirección de la que llega la conexión, así que con IPv6 pregunta en `2001:db8::1` puerto 113. oidentd responde por IPv4 e IPv6; abre el puerto TCP 113 también para IPv6 (paso 3). Un `/whois` de tu nick muestra `luis@bnc.example.org`.

La red también tiene que aceptar IPv6: si su nombre no tiene registro AAAA, xBNC conecta por IPv4, sea cual sea el bindhost.

**Cuando el bindhost y el servidor no tienen familia en común.** Un bindhost es IPv4 o IPv6. Si con esa familia no se llega al servidor (no tiene dirección de ella, o la rechaza), xBNC prueba las direcciones del servidor de la otra familia desde la dirección habitual de la máquina, y lo dice en los clientes («conectado por la otra familia»). El panel lo avisa en *Configuración → Dirección local*. Para conectar solo desde el bindhost, apágalo con el interruptor de ahí o con `/msg *status bindfallback off` (administradores); `bindfallback` solo muestra cómo está.

<a id="guide-cannot-connect"></a>

### Tu cliente IRC no conecta

El panel abre, pero HexChat, mIRC u otro cliente no consigue conectar a xBNC. Por orden:

1. **El firewall del proveedor.** Muchos proveedores tienen un firewall en su panel, aparte del del servidor. Abre el puerto IRC que muestra xBNC en *Conecta tu cliente IRC* (6697 por defecto), y también el 113 (ident) y el 80 (Let's Encrypt) si los usas.
2. **El nombre lleva al servidor:** `dig +short bnc.example.org` responde la IP del servidor.
3. **El puerto responde con TLS** (comando de abajo). Si no sale nada: el puerto está cerrado (punto 1) o xBNC no está en marcha (`sudo systemctl status xbnc`). `Verify return code: 0 (ok)`: el certificado es válido. Cualquier otro código: es el certificado hecho por xBNC; en HexChat marca **Accept invalid SSL certificates**, o pide uno verificado ([guía de arriba](#guide-certificate)).
   ```sh
   openssl s_client -connect bnc.example.org:6697 -servername bnc.example.org </dev/null 2>/dev/null | grep -E "subject=|Verify return"
   ```
4. **Los datos del cliente**, como en *Conecta tu cliente IRC*: servidor y puerto con **SSL/TLS** activado, y en **Contraseña del servidor** (/PASS): `usuario/red@dispositivo:contraseña`, la contraseña del panel. En HexChat el método de acceso es *Server password (/PASS password)*.
5. Si sigue sin conectar: `sudo journalctl -u xbnc -n 50 --no-pager` muestra por qué xBNC rechazó la conexión.

### Tu propio ident, sin la ~

Para que las redes muestren `luis@…` en lugar de `~luis@…` o `xbnc@…` (el administrador, una vez por servidor):

1. Las instalaciones nuevas y las actualizaciones lo hacen solas. Si no, en el servidor, en la carpeta de xBNC: `sudo ./scripts/ident.sh`. Instala oidentd si falta y lo deja todo configurado.
2. Si tu proveedor tiene un firewall en su panel, abre allí el puerto TCP 113.
3. Cada usuario pone el ident que quiera en el panel: *Redes → la red → Conexión → Ident*.
4. Reconecta la red: `/msg *status jump`. Un `/whois` de tu nick muestra `luis@…`.

Más detalles en [Ident (oidentd)](INSTALL.md#install-ident).

### Has olvidado tu contraseña

1. El administrador pone un servidor de correo (*Ajustes → Correo (SMTP)*) y la dirección pública del panel (`public_url`).
2. Cada usuario añade un correo de recuperación en *Tu cuenta*, o el administrador lo pone al crear el usuario y le envía una invitación.
3. En la página de entrada, **¿Has olvidado tu contraseña?** envía un enlace válido 30 minutos (48 horas las invitaciones). Sirve una vez y cierra todas las sesiones.
