<a id="guides"></a>

# Beginner guides

*Part of the xBNC 1.1.11 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

Short guides for the things people ask about most, in the order that works. Each one takes a few minutes.

### Notifications on your phone

1. Open *Your account → Notifications* and tick **Turn on notifications**.
2. **iPhone**: open the panel in Safari, tap Share → **Add to Home Screen**, open the panel from that icon and tap **Turn on for this device**. Without this step the iPhone does not allow notifications.
3. **Android or computer**: open the panel in Chrome, Edge or Firefox and tap **Turn on for this device**.
4. **Telegram**: talk to @BotFather, send `/newbot` and copy the token. Write anything to your new bot, ask @userinfobot for your chat id and put both in the panel.
5. **WhatsApp**: create an app at developers.facebook.com, add WhatsApp and copy the access token and the phone number id. Put your number with the country code (for example 34600111222).
6. Save and tap **Send a test notification**.

| No notification arrives | What to do |
| --- | --- |
| You are connected | With “Only when I have no client connected”, nothing arrives while an IRC client or the panel chat is open. Close them or untick it. |
| Do not disturb | Check the hours: they are in the time zone of *Your account*. |
| The conversation is muted | Look at the Muted list in *Notifications*, or the bell in the chat. |
| Push on the iPhone | The panel must be opened from the home screen icon and over https. |
| E-mail | There must be a mail server: ask the administrator, or use your own. |
| WhatsApp only works sometimes | More than 24 hours after your last message to that number, WhatsApp only delivers approved templates. |

### Identify with SASL (account and password)

1. Register your nick on the network first (for example `/msg NickServ REGISTER password e-mail`).
2. In *Networks → your network → Configuration*, tick **Identify me with SASL** and enter the account and password.
3. Save and reconnect. The Overview tab shows the network as identified.

If the network offers SCRAM-SHA-256, xBNC uses it on its own, so the password never travels; otherwise it uses PLAIN over TLS.

### Identify with a certificate (CertFP and SASL EXTERNAL)

On a network with NickServ, in this order:

1. Connect once identified with SASL (guide above).
2. *Modules → Client certificate (CertFP)*: turn it on and **untick** “Use SASL EXTERNAL if the network offers it” for now.
3. Tap **Generate certificate** and reconnect the network.
4. In the chat or your client: `/msg NickServ CERT ADD`, then `/msg NickServ CERT LIST` to check it.
5. Tick “Use SASL EXTERNAL if the network offers it” and reconnect.

Each network asks for its own fingerprint (SHA-1, SHA-256 or SHA-512). The module shows all three.

### Sign in from your IRC client with a certificate

This is the other direction: your client signs in to xBNC without a password.

1. Create a certificate in your client (HexChat, irssi, WeeChat…) and get its SHA-256 fingerprint, for example `openssl x509 -in client.pem -noout -fingerprint -sha256`.
2. In *Your account → IRC client certificates*, paste the fingerprint, give it a name and confirm with your password.
3. Connect your client to the xBNC TLS port with the user `alice/network` and no password (or with SASL EXTERNAL).

It only works on an IRC TLS port of its own, not on the port shared with the panel.

### Encrypted messages (FiSH)

FiSH hides your messages from the network's servers. It does not hide who talks to whom, and anyone with the key can read them.

1. Turn on *Modules → Message encryption (FiSH)*.
2. Channel: `/msg *crypt setkey #xbnc cbc:a-long-key`. Everyone in the channel needs the same key.
3. Private: `/msg *crypt keyx bob` agrees a key with bob (DH1080).
4. `+p hello` sends one message unencrypted; `/msg *crypt list` and `delkey` manage the keys.

Use FiSH in one place only: in xBNC or in your client, not in both (HexChat's FiSHLiM, for example, would encrypt the message a second time). With xBNC doing it, the panel chat and every device see the messages already decrypted.

### DCC

Turn on *Modules → DCC through xBNC* and send or accept files as usual from your client. The other person does not see your IP. Behind a router, set `public_ip` and the `[dcc]` ports in `xbnc.toml` and open those ports.

### Send e-mail with Gmail

Gmail, like most providers, does not accept your normal password from other programs: it needs an **app password**.

1. In your Google account, turn on **2-Step Verification** (Security → How you sign in to Google). Without it, app passwords do not appear.
2. Open `myaccount.google.com/apppasswords`, type a name (for example `xBNC`) and press **Create**.
3. Copy the 16 letters it shows. Google shows them only once.
4. In xBNC (*Settings → E-mail (SMTP)*, or *Your account → Notifications* with your own mail server): server `smtp.gmail.com`, STARTTLS on port `587`, your full Gmail address as the user name and the sender, and the 16 letters as the password (with or without spaces).
5. Press **Send test e-mail**.

| Provider | Server | Security and port | Password |
| --- | --- | --- | --- |
| Gmail | `smtp.gmail.com` | STARTTLS 587 (or TLS 465) | App password (needs 2-Step Verification) |
| Yahoo | `smtp.mail.yahoo.com` | TLS 465 | App password (Account security) |
| iCloud | `smtp.mail.me.com` | STARTTLS 587 | App-specific password (account.apple.com) |
| Outlook.com, Hotmail | — | — | They no longer accept passwords from other programs: use another provider. |

The panel shows these notes by itself when you type one of these servers. If the test fails with “Application-specific password required” or a similar message, you are using your normal password instead of the app password.

<a id="guide-certificate"></a>

### A verified certificate: from the IP to a domain

Installed with the server's IP, the panel and IRC use a certificate xBNC made itself, and browsers and clients warn about it. With a domain you get a free Let's Encrypt certificate with the padlock, on every port (the panel's 8443 and IRC's 6697 too): the certificate is for the domain, not for a port.

1. Point the domain to the server: in the DNS of your domain, an **A** record (and **AAAA** if it has IPv6), for example `bnc.example.org`, with the server's IP. Check it: `dig +short bnc.example.org` answers the IP.
2. Choose how Let's Encrypt checks that the domain is yours:
  - **Port 80** (the simplest): it must be open in the firewall, also in the one in your provider's control panel. Nothing else needs to use it; if Nginx is there, the installer answers through it.
  - **DNS**, without port 80: with Cloudflare, DigitalOcean, OVH, Linode or your own DNS server (rfc2136) and an API token in a file only root can read.
3. In the xBNC folder, run the installer again with the domain. Users, networks and history are kept, and a copy of the configuration is saved:
   ```sh
   # Port 80
   sudo ./scripts/install.sh --reconfigure --domain bnc.example.org --letsencrypt you@example.org

   # DNS (Cloudflare; the file has one line: dns_cloudflare_api_token = TOKEN)
   sudo ./scripts/install.sh --reconfigure --domain bnc.example.org --letsencrypt you@example.org \
     --dns cloudflare --dns-credentials /root/cloudflare.ini
   ```
4. Open `https://bnc.example.org:8443`: the padlock is there. In IRC clients, connect to `bnc.example.org` with TLS, with no certificate warning.
5. Check the automatic renewal: `sudo certbot renew --dry-run`. Each renewal copies the new certificate to xBNC and restarts it.

**Any other DNS provider, by hand.** It does not renew on its own: repeat it every 3 months.

```sh
sudo certbot certonly --manual --preferred-challenges dns -d bnc.example.org -m you@example.org --agree-tos
# Create the TXT record it shows (_acme-challenge.bnc.example.org), wait a few minutes, press Enter. Then:
sudo install -m 0644 -o root -g xbnc /etc/letsencrypt/live/bnc.example.org/fullchain.pem /etc/xbnc/tls/fullchain.pem
sudo install -m 0640 -o root -g xbnc /etc/letsencrypt/live/bnc.example.org/privkey.pem /etc/xbnc/tls/privkey.pem
sudo systemctl restart xbnc
```

Done by hand, also set the panel's address in `/etc/xbnc/xbnc.toml`, in `[web]`: `public_url = "https://bnc.example.org:8443"` (an installation made with the IP does not have that line; `--reconfigure --domain` adds it). It is the address in e-mail links (password reset, invitations) and the one the panel shows.

<a id="guide-vhost"></a>

### Your own host (vhost) with reverse DNS

What IRC shows after the `@` (`luis@bnc.example.org`) is not set by xBNC or by your client: the IRC server takes the IP the connection comes from and asks its reverse DNS (PTR). No bouncer can set any host it likes.

1. Pick a name of your domain that points to the server's IP (an A record), for example `bnc.example.org`. Do not use a name that points somewhere else (such as a website on another hosting): the network checks that the name leads back to the IP, and if not it shows the IP.
2. In your server provider's control panel, look for **Reverse DNS**, **rDNS** or **PTR** (usually under network or IPs) and set that name for the IP. Some providers do it through a support ticket.
3. Check it from your computer: `dig +short bnc.example.org` gives the IP and `dig +short -x IP` gives `bnc.example.org.` Both must match.
4. Reconnect: `/msg *status jump`.

- **One IP, one name.** Everything that connects from that IP shows the same name. If the server sends its own e-mail, mail servers also check that name.
- **Several IPs** (extra IPv4 or IPv6 addresses, each with its own PTR): an administrator chooses which one each network uses with `/msg *status setbindhost IP`, or for all the user's networks with `setuserbindhost`. The name works too: `/msg *status setbindhost bnc.example.org` uses the address of this server that the name points to (it is resolved on every connection). In the panel: *Networks → (network) → Configuration → Local address*. The name alone does not change the host: other people see the PTR of that address.
- **With several IPs, each pair must match both ways.** The PTR of each IP names a host, and that host points (A or AAAA) to that same IP. A common mistake is to cross them: the PTR of `2001:db8::2` says `bnc.example.org` but `bnc.example.org` points to `2001:db8::1`. Then the network shows the IP. Check every IP with `dig +short -x IP` and every name with `dig +short AAAA name` (or `A`).
- **The network's vhost** (`HostServ`, the `+x` of X or Q…) is given by each network and hides the real host. Both can be used together.

<a id="guide-ipv6"></a>

### IPv6: clients and networks over IPv6

If your server has an IPv6 address, xBNC can use it in both directions: your IRC clients and the panel can reach xBNC over IPv6, and xBNC can connect to the networks over IPv6 with its own name. The examples use `bnc.example.org` and `2001:db8::1`: put your own name and address.

1. **xBNC listens on IPv6.** In `/etc/xbnc/xbnc.toml`, change `0.0.0.0` to `[::]` in the `address` of `[[listen]]` and of `[web]`, for example `address = "[::]:6697"`. On Linux, `[::]` takes IPv4 and IPv6 at the same time (check that `sysctl net.ipv6.bindv6only` says `0`, the usual value). Restart: `sudo systemctl restart xbnc`, and check it with `ss -ltn | grep 6697`, which shows `[::]:6697`.
2. **The name clients use has an AAAA record.** In the DNS of your domain, add an **AAAA** record to `bnc.example.org` with the IPv6 address, next to its A record. Check it: `dig +short AAAA bnc.example.org` answers `2001:db8::1`. If Nginx serves the panel (installation with a domain), it already listens on IPv6 (`listen [::]:443`); with another web server, make it listen on IPv6 too, or clients that prefer IPv6 cannot open the panel.
3. **The firewalls let IPv6 in.** ufw opens IPv6 together with IPv4 when `IPV6=yes` is in `/etc/default/ufw` (the default). Your provider's firewall usually has separate IPv6 rules: open the same ports there (IRC, panel and 113).
4. **Test from your computer**, if it has IPv6: `nc -6 -vz bnc.example.org 6697` says *succeeded*. *Connection refused* means xBNC is not listening on IPv6 (step 1); no answer at all means a firewall (step 3).
5. **Your own host over IPv6 (PTR).** To show a name instead of the address when xBNC connects to a network over IPv6, set the reverse DNS of the IPv6 address in your provider's control panel, as in [the vhost guide](#guide-vhost): `dig +short -x 2001:db8::1` answers `bnc.example.org.` and that name has the AAAA record of step 2. Then choose that address for the network: `/msg *status setbindhost 2001:db8::1` (or `setuserbindhost` for all of a user's networks), and `/msg *status jump`. In the panel: *Configuration → Local address*.
6. **Ident over IPv6.** The network asks for the ident at the address the connection comes from, so with IPv6 it asks at `2001:db8::1` port 113. oidentd answers on IPv4 and IPv6; open TCP port 113 for IPv6 as well (step 3). A `/whois` of your nick shows `luis@bnc.example.org`.

The network must accept IPv6 too: if its name has no AAAA record, xBNC connects to it over IPv4, whatever the bindhost.

**When the bindhost and the server have no family in common.** A bindhost is IPv4 or IPv6. If a server cannot be reached with that family (it has no address of it, or it refuses it), xBNC tries the server's addresses of the other family from the usual address of the machine, and says so in the clients (“connected through the other family”). The panel warns about it in *Configuration → Local address*. To connect only from the bindhost, turn it off with the switch there or with `/msg *status bindfallback off` (administrators); `bindfallback` alone shows how it is.

<a id="guide-cannot-connect"></a>

### Your IRC client cannot connect

The panel opens but HexChat, mIRC or another client cannot connect to xBNC. In order:

1. **The provider's firewall.** Many providers have a firewall in their control panel, apart from the server's. Open the IRC port xBNC shows in *Connect your IRC client* (6697 by default), and also 113 (ident) and 80 (Let's Encrypt) if you use them.
2. **The name resolves to the server:** `dig +short bnc.example.org` answers the server's IP.
3. **The port answers with TLS** (command below). Nothing at all: the port is closed (point 1) or xBNC is not running (`sudo systemctl status xbnc`). `Verify return code: 0 (ok)`: the certificate is valid. Any other code: it is the certificate xBNC made itself; in HexChat tick **Accept invalid SSL certificates**, or get a verified one ([guide above](#guide-certificate)).
   ```sh
   openssl s_client -connect bnc.example.org:6697 -servername bnc.example.org </dev/null 2>/dev/null | grep -E "subject=|Verify return"
   ```
4. **The client's details**, as in *Connect your IRC client*: server and port with **SSL/TLS** on, and in **Server password** (/PASS): `user/network@device:password`, the password being the panel's. In HexChat the login method is *Server password (/PASS password)*.
5. Still nothing: `sudo journalctl -u xbnc -n 50 --no-pager` shows why xBNC refused the connection.

### Your own ident, without the ~

For networks to show `luis@…` instead of `~luis@…` or `xbnc@…` (administrator, once per server):

1. New installations and updates do it on their own. Otherwise, on the server, in the xBNC folder: `sudo ./scripts/ident.sh`. It installs oidentd if it is missing and sets everything.
2. If your provider has a firewall in its control panel, open TCP port 113 there.
3. Each user puts the ident they want in the panel: *Networks → the network → Connection → Ident*.
4. Reconnect the network: `/msg *status jump`. A `/whois` of your nick shows `luis@…`.

More details in [Ident (oidentd)](INSTALL.md#install-ident).

### Forgot your password

1. The administrator sets a mail server (*Settings → E-mail (SMTP)*) and the public address of the panel (`public_url`).
2. Each user adds a recovery e-mail in *Your account*, or the administrator adds it when creating the user and sends an invitation.
3. On the sign-in page, **Forgot your password?** sends a link valid for 30 minutes (48 hours for invitations). It works once and closes every session.
