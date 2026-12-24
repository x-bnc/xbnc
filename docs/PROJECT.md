# Project

*Part of the xBNC 1.1.11 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.11, published on 24 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

IRC clients and their scripts see the network as if they were connected to it directly: the network's own welcome, with the real server name and version, as the modern IRC documentation (modern.ircdocs.horse) describes it.

### Fixed

- **Clients got xBNC's welcome instead of the network's** (001 to 004): the server name was xBNC's address and the version was xBNC's, so scripts that read the server (`$server` in mIRC) or match the server software (for example `ircu2.*` or `snircd`) did not work. Now a client that connects gets the network's own 001 to 004, its ISUPPORT, its user count (LUSERS) and its MOTD, all with the real server name, and then a notice from `*status` with xBNC's name and version. Before the network has connected for the first time, xBNC's welcome is sent as before.
- **Your user modes** (for example `+ix`) are sent when a client connects (RPL\_UMODEIS 221), and follow every change.
- **Who set the topic and when** (RPL\_TOPICWHOTIME 333) is sent with the topic when a client connects.
- **The user list keeps the channel type** (`=` public, `@` secret, `*` private) instead of always `=`.
- **Clients with `userhost-in-names`** now get `nick!user@host` in the user list when they connect, as xBNC already announced, instead of the nick alone.
- **After a reconnection with another nick** (because yours was taken), clients that stayed connected are told the new nick with `NICK`; they kept using the old one.
- **TAGMSG** (typing notifications and reactions, which mIRC sends with message-tags) reaches the network with its tags, and the user's other clients see it. On networks without message-tags it is dropped quietly: before, it was sent without its tags and the server answered `421 TAGMSG Unknown command`. Clients without message-tags no longer get TAGMSG.
- **Missed channel messages on servers that give whole seconds** (ircu, the Undernet server): a message that arrived in the same second as something you wrote in that channel was taken as already read and was not played back. Messages received in that second now keep the time they arrived.
- **The nickname errors at login** follow the IRC documentation: `431` when no nick is given, and `432` with the rejected nick.
- **The parameters of the network (005)** are not listed twice when xBNC answers one itself (`CHATHISTORY`, `MSGREFTYPES`, `BOUNCER_NETID`).

All with regression tests that fail with 1.1.10.

### Tested with real IRC clients and servers

- **Clients:** irssi, WeeChat, EPIC5 (the BitchX family) and HexChat through xBNC, and exactly what mIRC sends (`testenv/clients/run.py`): login, channels with topic and users, messages both ways and no error replies. CI runs them on release branches.
- **Servers:** a client of xBNC gets the same greeting as a direct client of the server (`tests/real_ircd.rs`). CI now also runs the real-server tests against ircu (the Undernet server, with no CAP), Hybrid and ngIRCd, besides Ergo, InspIRCd, UnrealIRCd, Solanum and miniircd.
- **Documented** in English and Spanish: compatibility with IRC clients and what xBNC does with each IRCv3 capability (wiki, *How it works*).

<a id="roadmap"></a>

## Roadmap

What comes next, in no fixed order. It can change with what people ask for: propose ideas or vote for them in the [issues](https://github.com/x-bnc/xbnc/issues).

- **More notification channels**: ntfy, Gotify and Pushover.
- **Panel chat**: link and image previews (optional, with size limits), the typing indicator and multi-line messages (IRCv3).
- **SOCKS5 and Tor proxy** per network.
- **Backups encrypted with a password**.
- **“Download my data” and “Delete my account”** for each user.
- **More official plugins**, chosen from what users ask for.
- **An official IRC channel** for the community, announced here when it opens.
- **More languages** for the panel, the IRC messages and this wiki: each one is a file anyone can translate ([Translating xBNC](TRANSLATIONS.md#translations)).

What has already been done is in [What's new](#changelog).

<a id="contributing"></a>

## Contributing

xBNC is free software and every contribution helps: a bug report, an idea, a translation, a plugin or code.

### Reporting a problem

Open an [issue](https://github.com/x-bnc/xbnc/issues/new/choose) and include the version (`xbncd --version` or the panel footer), what you did, what you expected and what happened. For problems with a network, attach the test report of *Your account*: it has the capabilities and login state of each network, without passwords or messages. Security problems are never reported in public: see the [security policy](#security-policy).

### Proposing an idea

Open an issue explaining what you want to do and why. Talking about it first avoids work that does not fit.

### Code

```sh
cargo build
cargo test --all
cargo clippy --all-targets -- -D warnings
cargo fmt --all
```

- Code and comments are written in English; texts shown to people go to `locales/en.json` with their Spanish translation in `locales/es.json`.
- Every fix comes with a test that fails without it, so the problem cannot come back.
- A new API route is documented in `docs/openapi.json` (a test checks it).
- The panel is built into `web/dist`, which is committed with the changes to the panel.

The details are in [CONTRIBUTING.md](https://github.com/x-bnc/xbnc/blob/main/CONTRIBUTING.md).

### Translations and plugins

A translation is a file per language ([Translating xBNC](TRANSLATIONS.md#translations)). Plugins are written in C, Rust or any language that compiles to WebAssembly ([Writing plugins](PLUGINS.md#plugin-development)).

<a id="support"></a>

## Support the project

xBNC is free software and will stay free. If it is useful to you, a donation helps pay for test servers and for the time that goes into new versions, security checks and this wiki. One-time or monthly, any amount helps: [donate with PayPal](https://www.paypal.com/donate/?hosted_button_id=F5QRSQMDFXL28).

Not donating helps too: reporting bugs, translating, writing plugins or telling other people about xBNC ([Contributing](#contributing)).

<a id="security-policy"></a>

## Security policy

### Versions with security fixes

| Version | Fixes |
| --- | --- |
| 1.0.x | Yes |
| 0.x | No: update to 1.0 |

### How to report a vulnerability

Do not open a public issue. Use GitHub's private advisory: [Report a vulnerability](https://github.com/x-bnc/xbnc/security/advisories/new). If you cannot use it, open an issue asking for a private contact, without any detail of the problem.

If you can, include the version, the part affected (IRC, panel, API, plugins, installer…), the steps to reproduce it and what someone exploiting it could achieve.

### What you can expect

- An answer within 3 days at most.
- An assessment within 7 days: if it is confirmed, its severity and a plan.
- A fix published within 90 days at most, sooner if it is serious, keeping you informed.
- Credit in the release notes, unless you prefer not to appear.

Please do not publish the details until a fixed version is out or 90 days have passed, whichever comes first. The scope is everything in the repository: the server, the panel, the API, the SDK, the official plugins and the installer. What xBNC protects and how is in the [threat model](THREAT_MODEL.md#threat-model).

<a id="license"></a>

## Licence

xBNC is free software under the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0): you can use it, study it, change it and share it, also commercially.

- Keep the licence and the copyright notices when you share it or a work based on it.
- Say which files you have changed.
- It comes without warranty.

xBNC is written from scratch and includes no code from other bouncers. The libraries it uses and their licences are in [THIRD\_PARTY\_LICENSES.md](https://github.com/x-bnc/xbnc/blob/main/THIRD_PARTY_LICENSES.md); the full text of the licence is in [LICENSE](https://github.com/x-bnc/xbnc/blob/main/LICENSE).
