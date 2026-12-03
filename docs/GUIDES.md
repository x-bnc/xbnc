<a id="guides"></a>

# Beginner guides

*Part of the xBNC 1.1.3 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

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

### Your own ident, without the ~

For networks to show `luis@…` instead of `~luis@…` or `xbnc@…` (administrator, once per server):

1. On the server, in the xBNC folder: `sudo ./scripts/ident.sh`. It installs oidentd if it is missing and sets everything.
2. If your provider has a firewall in its control panel, open TCP port 113 there.
3. Each user puts the ident they want in the panel: *Networks → the network → Connection → Ident*.
4. Reconnect the network: `/msg *status jump`. A `/whois` of your nick shows `luis@…`.

More details in [Ident (oidentd)](INSTALL.md#install-ident).

### Forgot your password

1. The administrator sets a mail server (*Settings → E-mail (SMTP)*) and the public address of the panel (`public_url`).
2. Each user adds a recovery e-mail in *Your account*, or the administrator adds it when creating the user and sends an invitation.
3. On the sign-in page, **Forgot your password?** sends a link valid for 30 minutes (48 hours for invitations). It works once and closes every session.
