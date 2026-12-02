# Project

*Part of the xBNC 1.1.1 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.1, published on 1 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

A patch release: every IRC command in the panel chat, and help with Gmail and other e-mail providers. Updating from 1.1.0 needs nothing special.

### Added

- The panel chat accepts every IRC command, as a client does: /whois, /whowas, /oper, /kill, /list, /motd, /stats, /wallops and any other. The server's replies appear in the conversation where the command was typed (WHOIS and LIST as clear sentences), and your own modes and wallops are shown too. New shortcuts: /quote (or /raw) sends a line as typed, /ctcp, /ns, /cs, /ms, /hs and /bs for the services, /names and /clear. Only the commands of the connection itself (/quit, /pass, /user, /cap…) stay out.
- Notes for well-known e-mail providers under the mail server fields: Gmail, Yahoo and iCloud need an app password (with how to create it and the right server and port), and Outlook.com and Hotmail no longer accept passwords from other programs.
- A guide in the wiki to send e-mail with Gmail and an app password, with the settings of other providers.

### Fixed

- A /list of a large network (tens of thousands of channels) no longer disconnects a slow client: if its connection cannot keep up, xBNC leaves channels out and says how many at the end. Its replies only ever go to the device that asked. The panel chat shows the first 500 channels and how to narrow the list.
- The Docker image builds again (the plugin SDK, part of the workspace, was missing from it).
- Plugins built with recent Rust or clang load: they use WebAssembly reference types by default, which the sandbox now accepts, within the same table limits. The SDK still builds for the baseline instruction set, so its plugins also load on older xBNC.
- The WebAssembly engine is updated to wasmi 2.0.4 (2.0.0 was withdrawn by its authors).
- The .deb package points to https://xbnc.org, and the package script builds whichever of .deb and .rpm the machine can.
- Automatic checks on GitHub: a new clippy lint, the tests against UnrealIRCd and Solanum, a time limit too tight for ARM machines, and Dependabot now proposes updates once a month and no major versions.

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
