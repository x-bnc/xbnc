# What xBNC is

*Part of the xBNC 1.1.12 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What xBNC is](#intro)
- [How it works](#how-it-works)

<a id="intro"></a>

## What xBNC is

xBNC is an **IRC bouncer**: a program that stays connected to your IRC networks around the clock, even when you close your client or switch off your computer. When you come back, it gives you what you missed, exactly once on each device.

You install it on a server of your own (a VPS, a Raspberry Pi, a computer at home), use it with your usual IRC client and configure everything from a web panel, or from IRC with `/msg *status`. It is a single program written in Rust, with the panel built in.

<a id="persistent"></a>

### Persistent: it keeps working while you are away

- xBNC runs on your server as a system service, not on your computer. Closing the IRC client, switching off the computer or losing coverage on the phone does not take you off IRC: your nick stays in its channels.
- While you are away it stores every message of your channels and private conversations in its database, marks you as away, identifies you to the network services and runs your modules and plugins.
- When you come back, each device receives what it missed, with the original time and without repeating what it already saw.
- If the network drops the connection, xBNC reconnects by itself and joins your channels again. If the server reboots, systemd starts xBNC again and it reconnects; if xBNC stops because of an error, systemd restarts it. The history is on disk, so nothing stored is lost.

- **24** native modules, configured per network
- **18** official WebAssembly plugins
- **2+** languages: English and Spanish built in, and any other with a translation file

### What it includes

- **Bouncer:** permanent connections to several networks per user, with verified TLS, SASL SCRAM-SHA-256, PLAIN and EXTERNAL, automatic reconnection with growing delays and flood protection towards the server.
- **Several devices at once:** what you write on one appears on the others, and each one keeps its own account of what it has read.
- **History:** channels and private messages with full-text search, filters, TXT and JSON export, general and per-channel retention, and per-user quotas.
- **Full IRCv3** with servers and clients ([complete list](IRCV3.md#ircv3)); classic clients see plain old IRC.
- **Web chat** in the panel, a mentions view and read markers shared between devices.
- **Notifications** of mentions and private messages by Telegram, WhatsApp, Discord, e-mail, a web address of your own or browser and phone push notifications.
- **Connection:** IPv4 and IPv6, your own outgoing address (vhost) per network or per user with the other family when that one cannot reach the server, every address of a server tried in turn, your own ident, and DCC through xBNC without revealing your IP.
- **24 modules** (services login, automatic away, auto op, FiSH encryption, detached channels, scheduled tasks…) and **18 plugins** already installed (trivia, polls, reminders, weather…).
- **Multi-user:** five roles, quotas, suspension, audit log, two-step verification, passkeys, OpenID Connect and LDAP.
- **Data:** SQLite or PostgreSQL, active/standby high availability, backups from the panel or the command line, migration from another bouncer.
- **Administration:** web panel, REST API with tokens, WebSocket, Prometheus metrics with a Grafana dashboard, alerts in the panel, over IRC and by webhook.
- **Security:** [RBL / DNSBL blocklists](USERS_AND_SECURITY.md#security), blocking of password attacks by address (IPv6 by /64) and by account, sign-in with IRC client certificates, Argon2id, encrypted credentials, CSRF, CSP, an unprivileged service, sandboxed plugins and continuous *fuzzing*.
- **Updates:** releases built by GitHub with checksums, a signature and a provenance attestation, a notice when a new version is out and updating with one click from the panel.

> **Version 1.1.12, stable.** Every version is tested on real networks before it is published. What was tested and how to report a problem: [Tested on real networks](TESTING.md#beta).

<a id="how-it-works"></a>

## How it works

```text
Your devices                          xBNC                          IRC networks

Laptop  · HexChat  ──┐       ┌─────────────────────┐       ┌──▶ irc.example.org
Phone   · Goguma   ──┼──────▶│ always connected    │───────┼──▶ irc.example.net
Browser · panel    ──┘       │ history per device  │       ├──▶ irc.example.com
(off: nothing is lost)       │ modules and plugins │       └──▶ …
                             │ web panel and API   │
                             └─────────────────────┘
        TLS · user/network@device              TLS · SASL · services
```

Your IRC client no longer connects to the network but to xBNC. xBNC keeps **one connection per network** that is not cut when you close the client, and presents itself to each device as if it were that network's server.

1. **You connect** with the server password `user/network@device:password`. The device name (`@laptop`, `@phone`) is optional, but it lets each device keep its own account of what it has read.
2. **xBNC brings you up to date**: it joins your channels for you, sends the topic and the user list, and plays back the messages that arrived since your last connection on that device, without repeating what you already saw.
3. **While you are away**, xBNC stays in the channels, stores the history, answers CTCP, marks you as away and runs your modules and plugins.
4. **All your devices stay in sync**: what you write on the phone appears on the laptop, and read markers are shared.

### What you get when you connect

1. The network's own welcome, as a direct connection gets it: the server's name and version (001 to 004), its parameters (ISUPPORT) and its user count (LUSERS).
2. The network's MOTD (unless you turn on [Hide the MOTD](MODULES.md#mod-block_motd)) and your user modes, followed by a notice from `*status` with xBNC's name and version.
3. The channels you are in, with their topic and user list.
4. The messages this device has not seen. If the client does not support `server-time`, each message starts with the date and time in brackets.
5. If you missed private messages or mentions, a summary from `*status` (module [Automatic away](MODULES.md#mod-away)).
6. If the network is disconnected, a notice from `*status` with the reason.
7. This server's message of the day, if a superadministrator has set one (`/msg *status setmotd`).

### Compatibility with IRC clients

xBNC presents itself to each client as the network's server, following the [modern IRC documentation](https://modern.ircdocs.horse/), so any IRC client works with it. Each client gets only the IRCv3 capabilities it asked for: what it did not ask for is converted to the classic form or left out, as a server does.

| Client | Checked through xBNC |
| --- | --- |
| mIRC | `$server` and the server version (002 and 004) are the network's, the lag check (PING and PONG), and its typing notices (`TAGMSG`) never answered with `421 Unknown command`. mIRC only runs on Windows: the test sends exactly what it sends. |
| irssi | Login, channels with topic and users, messages both ways, no error replies. |
| WeeChat | The same, with every capability it asks for (`message-tags`, `echo-message`, `batch`, `userhost-in-names`…). |
| HexChat | The same, with its login by server password. |
| EPIC5 (the BitchX family) | The same, with the login in the user name and the password alone (`USER user/network@device`, `PASS password`), for clients whose server line uses `:` as a separator. |

Other clients (Textual, KVIrc, Konversation, Quassel, Goguma, The Lounge…) are not part of these tests, but they follow the same standard. Messages about capabilities:

| Capability | What xBNC does |
| --- | --- |
| `server-time` | The time of each message, also in the playback. Without it, played-back messages start with the date and time in brackets. |
| `message-tags` | Tags of the messages. Client-only tags (such as `+draft/reply`) reach the network with `PRIVMSG`, `NOTICE` and `TAGMSG` (typing, reactions) when the network has `message-tags`, and the user's other clients see them; on networks without it, a `TAGMSG` is dropped quietly. More than 4094 bytes of tags is refused with `417`. Clients without `message-tags` never get `TAGMSG`. |
| `echo-message` | The client gets back what it sent, with the time and the message id. |
| `batch`, `draft/chathistory`, `draft/event-playback` | The history comes in batches on request, from xBNC's own history. |
| `multi-prefix`, `userhost-in-names` | All the prefixes and `nick!user@host` in the user list; without them, only the highest prefix and the nick. |
| `extended-join`, `away-notify`, `account-notify`, `account-tag`, `chghost`, `invite-notify`, `setname` | Only for clients that asked for each one; the others get the classic messages. |
| `sasl` | Login with SASL PLAIN, or with a client certificate (EXTERNAL) when the client presents one, instead of the server password. |
| `draft/read-marker` | Read markers shared between the user's devices; each channel's marker comes with its JOIN. |
| `soju.im/bouncer-networks` | Clients that list and choose networks themselves (Goguma, gamja). |

Tested with the servers Ergo, InspIRCd, UnrealIRCd, Solanum, ircu (Undernet, with no CAP), Hybrid, ngIRCd and miniircd (see [Test environment](TESTING.md#test-environment)).

### History without duplicates

- Each device (the `@name` of the login, or `default` if you give none) has a cursor per network: the last message delivered to it. Two connections with the same name share the cursor.
- When it connects it receives the messages after its cursor, up to `playback_max` (1000 by default). A new device receives the most recent `new_client_playback` messages (100 by default).
- Cursors are saved on disconnection and every 5 seconds, and never go backwards. If the process stops abruptly, at most a few seconds are repeated.
- Clients with `draft/chathistory` get no automatic playback: they ask for what they need with `CHATHISTORY` (up to `chathistory_max`, 500 by default).

### The connection to each network

- States: disconnected, registering and connected. During registration the IRCv3 capabilities, SASL and the nick (with an alternative if it is taken) are negotiated.
- Maximum registration time: 60 seconds. If the server is silent for 90 seconds it is sent a PING, and after 180 the connection is considered lost.
- Automatic reconnection with delays growing from 5 seconds to 5 minutes, with a random ±20 % variation so that thousands of networks do not come back in the same second. If the network says you are reconnecting too fast, xBNC waits at least 2 minutes.
- Output to the server goes through a rate limiter (a burst of 9 lines, then 2 per second) so the network does not throw you out for flooding.
- The server's TLS certificate is always verified against the system's root certificates. For a network with its own or an expired certificate you can trust that particular certificate by its SHA-256 fingerprint (`/msg *status addfingerprint`); there is no option to turn verification off.
- Each network can have backup servers (`/msg *status addserver`). If connecting to a server fails, xBNC tries the next one a second later; after going through the whole list it goes back to the growing delays. If a server that was connected drops the connection, xBNC first goes back to that same server.
- The local address used to connect (vhost) can be set per network or per user (`/msg *status setbindhost`, administrators only).
- Only administrators can connect a network or a backup server to this machine or its local network (for example `127.0.0.1` or `192.168.1.10`); other users get “internal address”. To allow it for everyone, for example with an IRC server on the same machine, set `private_networks = true` in `[limits]`.
- If a line is not UTF-8 it is read as Windows-1252, so accented letters from old clients show correctly.

### Virtual users

xBNC adds “users” whose names start with `*`. They do not exist on the network: they are the way to talk to xBNC from any client. `*status`, `*notes`, `*watch`, `*crypt`, `*ignore` and one per plugin (`*trivia`, `*remind`…). See [IRC commands](COMMANDS.md#commands).
