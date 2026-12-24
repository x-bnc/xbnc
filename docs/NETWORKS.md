<a id="networks"></a>

# Networks

*Part of the xBNC 1.1.11 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

### Settings of a network

In the panel, *Networks → (your network) → Configuration*. Also with the API (`PATCH /networks/{id}`) or the command line.

| Setting | What it is |
| --- | --- |
| Short name | The one you use to log in (`alice/example`). Changing it does not cut the connection. |
| Server and port | Address of the network. Port 6697 with TLS by default. |
| TLS | Encrypted connection to the network. The server's certificate is always verified. |
| Nick | Your nick on the network. If it is taken when connecting, xBNC adds “\_” and, with [Keep nick](MODULES.md#mod-keepnick), goes back to it as soon as it is free. |
| User (ident) and real name | The USER fields. By default, the nick. |
| Server password | Sent with PASS when connecting. Stored encrypted and never shown again. |
| SASL account and password | SASL identification: SCRAM-SHA-256 if the network offers it (the password never travels), PLAIN otherwise. For SASL EXTERNAL, use a [client certificate](MODULES.md#mod-cert). |
| Enabled | When off, xBNC does not connect to that network. |
| Commands on connect | Lines sent after connecting and before joining the channels (see below). |
| Channels | Saved channels, with their key (encrypted). A /join or /part from the client is saved on its own. |
| Retention per channel | How long a channel's history is kept: the server setting, nothing, forever or N days. |
| Backup servers | Other servers of the same network that xBNC tries in turn if the current one fails, each with its port, TLS and password. In *Configuration → Servers*, where you can also reconnect to any of them, or with `/msg *status addserver` (see [IRC commands](COMMANDS.md#commands)). |
| Trusted certificates | SHA-256 fingerprints of server certificates accepted even if they do not validate (self-signed or expired). In *Configuration → Trusted certificates*: *Read certificate* shows the server's fingerprint and *Trust this certificate* accepts exactly that one. Or with `/msg *status addfingerprint`. |
| Local address (vhost) | The IP of this server used to connect to the network, or a name that points to it; empty uses the usual address. In *Configuration → Local address* (it is checked before saving and the address in use is shown), the default for all of a user's networks in *Users → Edit*, or with `/msg *status setbindhost`. Administrators only. If the server cannot be reached with the family of that address (IPv4 or IPv6), xBNC uses the other family, unless it is turned off there or with `/msg *status bindfallback off`. |
| Disabled channels and order | A disabled channel stays saved but is not joined; the order is the joining order when connecting. In the *Channels* tab: the *Active* switch, *Hidden in clients* (it keeps recording, as with `detach`) and the arrows of *Order*. Or with `/msg *status disablechan`, `detach` and `movechan`. |
| Move to another user | Administrators: the network, its channels and its history go to another user, who logs in with the new name. In *Configuration*, or with `/msg *status movenetwork`. |
| Raw traffic | The *Raw traffic* tab records what xBNC and the server send each other, for up to 30 minutes or 2000 lines, with passwords hidden. Nothing is recorded until you tap Start capture; Stop and clear forgets it. |

### Commands on connect

They are written as in your client, one per line (up to 20, of 510 characters each), and stored encrypted because they often contain passwords. `$nick` is replaced by your current nick. Allowed: `/msg` (or `/privmsg`, `/query`), `/notice`, `/quote` (or `/raw`) and any IRC command with a slash (`/mode`, `/away`…). A line without a slash is sent as it is.

```
/mode $nick +x
/msg x@channels.example.org login YOUR_USER YOUR_PASSWORD
AWAY :Connected from xBNC
```

To identify with X, NickServ, Q or AuthServ the [Services login](MODULES.md#mod-services) module is better: it waits for the network to confirm the login before joining the channels, and with X it uses Login on Connect.

### X (CService)

Networks with the **X** service often have neither SASL nor TLS. Turn on [Services login](MODULES.md#mod-services) with your X account: with *Login on Connect* the account travels in the server password (`+x! account password`), so your real IP is never seen and you join the channels already with your hidden host.

```text
*** Your host is now y2k.users.example.org
* y2k has joined #xbnc
<*status> xBNC v1.1.11 - https://xbnc.org
```

- With [Invite and unban](MODULES.md#mod-invite), if you cannot join one of your channels, xBNC asks X for `INVITE` or `UNBAN`.
- [Ignore](MODULES.md#mod-ignore) uses `SILENCE` where the network has it: messages from the people you ignore do not even reach xBNC.
- Some networks allow nicks of at most 12 characters; the away nick is shortened automatically.
- Many channels still use Latin-1: xBNC always understands it, and with [Character encoding](MODULES.md#mod-charset) you can write to them in Latin-1.
- Without TLS, the X password travels in clear text to the server, as with any client.

### NickServ with SASL (Atheme, Anope)

Identification by **SASL**: put your account and password in the network configuration. You can also use a certificate ([Client certificate](MODULES.md#mod-cert)) with SASL EXTERNAL: generate the certificate in the panel, connect identified, type `/msg NickServ CERT ADD` and reconnect. If your nick is taken when connecting, [Services login](MODULES.md#mod-services) with “Recover my nick” sends `REGAIN` or `GHOST`, whichever the services understand.

### NickServ without SASL

You identify with `IDENTIFY account password` after connecting. Choose NickServ in Services login, or “Automatic”. ChanServ handles invitations and unbans.

### Q

The **Q** service (`AUTH` to its full address) and `+x`. Services login does it for you; invite and unban use `INVITE` and `UNBANME`.

### AuthServ

srvx services: `AUTH account password` after connecting. Services login sends it to the full address when the network asks for it.

### Networks without services

Without NickServ anyone could take that nick. That is why, in “Automatic”, xBNC **never sends your services password** on these networks and says so in `*status` and in the log. Some of them offer optional SASL: use it if they do. To keep op without services, use [Get op back when left alone](MODULES.md#mod-autocycle).

### Certificate fingerprints

Each network asks for its own fingerprint of the client certificate: SHA-1, SHA-256 or SHA-512. The panel shows all three.
