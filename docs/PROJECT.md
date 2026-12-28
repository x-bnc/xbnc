# Project

*Part of the xBNC 1.1.12 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.12, published on 25 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

A full review of 1.1.11 against the IRC and IRCv3 documentation. No security problem was found; these are the IRC details it found, each with a regression test that fails with 1.1.11.

### Fixed

- **A message to several targets** (`/msg #a,#b hello`) reached the network well, but the user's other devices, the history and the read marker showed it as one conversation called "#a,#b". Each target is now its own conversation. With encryption on, each target is sent separately with its own key.
- **Read markers** (`draft/read-marker`, used by Goguma and gamja): each channel's marker now comes after its JOIN and before the end of the user list, as the specification requires, also when joining a channel and with `` when there is none. `MARKREAD ` and lists of targets are refused.
- **Client-only tags** (such as `+draft/reply`, a reply to a message) now reach the network with PRIVMSG and NOTICE when it supports `message-tags`, as the specification requires. More than 4094 bytes of tags is refused with `417`, never cut.
- **Capability replies after logging in** (`CAP LIST`, `CAP REQ`…) carry the nick instead of `*`.
- **SASL again after logging in** answers `907` (already logged in) instead of `904`.
- **The channel type** (secret `@`, private `*`) follows `MODE +s`/`+p` for devices that connect later.
- **A device that connects while the network is reconnecting** no longer makes another device miss the new nick.
- **C plugin SDK:** very long numbers (`u_atoi`, `xbnc_int`, `u_num_round`) stop at the largest value instead of overflowing, and durations over ten years are refused. Found by fuzzing the SDK helpers with sanitizers. The official plugins behave the same.

### Tests

- CI runs InspIRCd with its own configuration: the Docker image limits connections from one address, which the tests make several of. The tests against real servers run one at a time, and a refused connection shows the server's reason.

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
