# Project

*Part of the xBNC 1.1.0 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.0, published on 24 November 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

Password reset by e-mail, the mail server set from the panel, finer notifications (keywords, do not disturb, WhatsApp), DNS blocklists, SASL SCRAM-SHA-256, sign-in with IRC client certificates and a better panel chat. Updating from 1.0.0 needs nothing special: `update.sh` upgrades the database and goes back on its own if something fails.

### Added

- Panel chat: clicking a person in the channel opens their options: private message and, for channel operators, give or take op and voice, kick, kick with a message and kick + ban (the reason is asked first; the ban uses `!@host` when the host is known). Halfops get voice, kick and ban. The member list follows mode changes live and shows every status (`@+`).
- Panel chat: joins, parts and quits show who and from where: "bob (bob@203.0.113.7) joined #xbnc", live and in the history.
- Panel chat: an X closes a private conversation (in the list and in its header). The history is kept, and the conversation comes back by itself when a new message arrives.
- Mail server from the panel: superadministrators set the SMTP server in *Settings → E-mail (SMTP)* (server, port, STARTTLS/TLS/none, user, password stored encrypted, sender) with a test e-mail button, without editing `xbnc.toml` or restarting. `[smtp]` in `xbnc.toml` keeps working and is used while nothing is saved in the panel. A stored password is only reused for the same server and user.
- Each user can send their e-mails through their own mail server (*Your account → Notifications*): only TLS or STARTTLS, ports 465, 587, 25 or 2525, public addresses only (checked again when connecting), password stored encrypted and never shown.
- Password reset by e-mail: a recovery e-mail in *Your account* (changing it needs the current password) and "Forgot your password?" on the sign-in page. The link works once, for 30 minutes, only the newest one works, any new password cancels it, the answer is the same whether the account exists or not, and every session is closed after the change; the owner gets an e-mail telling them. It is offered only with a mail server and a public address (`public_url`). Accounts whose password lives in LDAP are not reset here.
- E-mail when creating users: administrators can give a new user their recovery e-mail and send them an invitation (a link valid for 48 hours to choose their own password, so nobody else knows it). In *Edit* they can see and change it and send the link again. Users without a recovery e-mail see a reminder on the Home page.
- Finer notifications (*Your account → Notifications*): your own keywords notify like your nick (whole words, any case, up to 20); do not disturb hours in your time zone (they may cross midnight); and muted conversations: a bell in the chat header mutes a channel or a private conversation, and a whole network can be muted from the settings.
- Sign-in notices: users can be told when someone signs in to their account (panel or IRC client) from a new address (not used in the last 90 days, the default), every time, or never, through their notification channels. Administrators can also be told about sign-ins from new addresses (*Settings → Alert notifications*), over IRC and the alert webhook.
- WhatsApp notifications through the WhatsApp Business Cloud API (*Your account → Notifications*): your access token (stored encrypted, never shown), phone number ID and destination number, as a plain message or with an approved template.
- New administrator alerts (*Settings → Alert notifications*): TLS certificate about to expire (14 days by default), little free disk space (500 MB by default) and failed automatic backup, over IRC and the alert webhook.
- DNS blocklists (DNSBL) in *Security*: sign-ins from addresses listed in DroneBL (or the lists you choose) are refused, on the panel and on IRC. Off by default, with exceptions (CIDR), a cache and a button to check an address. If a list does not answer, the sign-in goes ahead.
- SASL SCRAM-SHA-256 towards IRC networks: used instead of PLAIN when the network offers it, so the password never travels; if the network refuses it, xBNC falls back to PLAIN.
- Sign in from an IRC client with a TLS client certificate (CertFP): add its fingerprint in *Your account → IRC client certificates* (the password is asked) and connect with SASL EXTERNAL or without a password. Only on the IRC TLS port (not on the port shared with the panel).
- Raw traffic of a network (*Networks → network → Raw traffic*): records what xBNC and the server send each other, for up to 30 minutes or 2000 lines, with passwords hidden, to find out why something fails.
- Detached channels come back by themselves with more rules: when someone writes one of your words, or when the channel gets busy (a number of messages in a few minutes), besides mentions and chosen nicks.
- `scripts/security-check.sh` runs cargo audit, cargo deny, strict clippy, cargo geiger, fuzzing, npm audit, shellcheck and gitleaks with a summary by severity, and GitHub runs it every week with CodeQL and Dependabot.

### Changed

- Installer and updates in a git clone: `git pull && sudo ./scripts/update.sh` now uses the program that matches the sources. A local build older than the sources is rebuilt instead of reused, and an up-to-date build is preferred to the ready-made one in `bin/` when it is newer.
- A clean git clone exactly on a release tag downloads the official release program for the machine (x86\_64 or ARM) instead of building it, after checking it against the release `SHA256SUMS` and its version. A clone with local changes, on another commit or from another origin is built as before. The download is kept in `/var/cache/xbnc`.
- `--reconfigure` keeps the current ports (one port, or the panel and IRC ports) as the defaults of the questions, instead of the factory ones.
- The plain-text IRC port (`--plain-port`) is checked like the others: if it is in use or equal to another xBNC port, the installer offers the next free one (or turning it off) instead of writing a configuration that would not start.
- The summary at the end of the installer shows the local network address only when it is a private one, and the router note only when the address is private.
- The installer and `update.sh` no longer use a ready-made binary in `bin/` that is not of the version being installed (an old `.zip` folder updated with git), so a newer version can never be replaced by an older program.
- Update notices check the official repository (`x-bnc/xbnc`) when no repository is configured, so they work out of the box.
- The API description served at `/api/openapi.json` always carries the running version, and documents every new route.
- Database schema 14 (recovery e-mail, reset and invitation links, client certificates); it is updated automatically, and `update.sh` restores the previous database if the new version does not start.
- Panel chat scrolling: new messages no longer move the view while you read older ones (a "New messages" button takes you down), only the message box scrolls, loading earlier messages keeps your place, and channels with thousands of people stay smooth.
- *System* on the Home page: the meters show the average of the last two minutes, the peak and the total since xBNC started, instead of the last 2-second sample (which read 0 most of the time on a quiet bouncer). Messages are counted per minute, small values show as "\<1 B/s" instead of 0, and the panel chat counts as client traffic.

### Fixed

- Changes made from the panel or the CLI (a profile photo, settings, networks, users) are written to disk at once (SQLite `synchronous=FULL`), so they survive the machine being switched off right away, such as a virtual machine stopped from its host. The message history keeps its batched writes, so performance does not change.
- The profile photo did not show right after signing in (it came back after reloading or changing the language): the sign-in answer now carries it, like the rest of the session.
- E-mails with accents (Spanish texts): the subject is encoded as the standard asks (RFC 2047) and the text is sent in UTF-8 base64, so "sesión" no longer shows as "sesiÃ³n" in mail programs.
- PostgreSQL: moving the read marker of a conversation a second time failed ("column reference ts is ambiguous"), so what was read on one device was not kept for the others. SQLite was not affected.
- The CPU figure read close to 0 with more than one panel open (each one restarted the measurement), and memory was under-reported on machines with pages larger than 4 KiB, such as the Raspberry Pi 5.

<a id="roadmap"></a>

## Roadmap

What comes next, in no fixed order. It can change with what people ask for: propose ideas or vote for them in the [issues](https://github.com/x-bnc/xbnc/issues).

- **Ready-made program for ARM** (Raspberry Pi, ARM VPS). Today the installer builds it on those machines, which takes longer.
- **The official signed plugin catalogue switched on**, so plugin fixes and new plugins reach every server without waiting for a new version of xBNC.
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
