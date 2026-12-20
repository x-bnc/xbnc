# Project

*Part of the xBNC 1.1.8 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.8, published on 18 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

Connections to IRC servers that try every address, updates from the panel for installations made with `install.sh`, releases built by GitHub with a provenance attestation, and *Your account* and *Settings* in sections that open and close. Updating from 1.1.7 needs nothing special: run `update.sh` as always, and from then on the panel can install the next versions by itself.

### Fixed

- **A server with several addresses no longer fails because of the first one.** Before, one 30-second limit covered the whole connection: when the first address of a server did not answer, the time ran out there and the others were never tried. Now each address (up to 8) has its own 10-second limit, with 45 seconds in all, and the next one is tried when one fails.
- **The connection error says what happened with each address**, for example `irc.example.org: 2001:db8::5: no answer in 10 s; 192.0.2.5: connection refused`, instead of only the last system error.
- **A local address (bindhost) of one family no longer leaves a network without connection.** If the server cannot be reached from an IPv6 bindhost (or an IPv4 one), xBNC tries its addresses of the other family from the usual address of the machine, and says so in the clients. An administrator can turn it off per network with `/msg *status bindfallback off` or in the panel.
- *Settings → Updates* showed the command of a new installation to installations made with `install.sh`; it now shows the update command for how xBNC was installed (`update.sh`, the package manager or Docker).
- The limit of three runs in five minutes of `xbnc-update.service` was in the wrong section of the unit, and systemd ignored it.

### Added

- `/msg *status bindfallback [on|off]` and, in *Networks → network → Configuration → Local address*, a warning when the local address and the server have no family in common, and a switch to use the other family or not.
- **Notice of a new version** to the administrators, once per version: a `*status` notice in their IRC clients, the alert webhook and their own notifications (phone, Telegram, WhatsApp, Discord, e-mail or web address).
- **Update now** in *Settings → Updates* also for installations made with `scripts/install.sh`: xBNC downloads the release .zip, checks its Ed25519 signature, and a root helper (`xbnc-update.path` and `xbnc-update.service`, installed by `install.sh` and `update.sh`) checks it again and runs its `scripts/update.sh`, with a backup and going back by itself if the new version does not start. Only releases signed with the release key are installed; the key of the official releases comes inside xBNC.
- The release notes in *Settings → Updates* are formatted (headings, lists, code and links), in the language of the panel, and without the installation instructions.
- *Your account* and *Settings* are organised in sections that open and close: they start closed, each person's open sections are remembered in their browser, a link such as `/settings#updates` opens its section, and they work with the keyboard and screen readers. The notifications have one section per channel: phone or computer, Telegram, WhatsApp, Discord, e-mail and your own web address.
- `packaging/release-zip.sh` and `packaging/release-notes.sh`, used by the release workflow and runnable by hand.

### Changed

- **Releases are built by GitHub from the tag** (`.github/workflows/release.yml`, on every `vX.Y.Z` tag): the programs for x86\_64 and ARM (glibc 2.28), the .zip, `SHA256SUMS` and a build provenance attestation (`gh attestation verify xbnc-1.1.8.zip --repo x-bnc/xbnc`), signed when the release key is set. The same tag always gives the same .zip.
- The .zip no longer brings the programs: `bin/SHA256SUMS` holds their checksums, and the installer and `update.sh` download the one for the machine from the release and use it only if it matches (it is kept in `/var/cache/xbnc`). On other machines, or if it cannot be downloaded, they build it as before.
- The release notes on GitHub are in English and Spanish and explain how to install, how to update from an earlier version and how to check the download.
- `uninstall.sh` also removes the update helper.

<a id="roadmap"></a>

## Roadmap

What comes next, in no fixed order. It can change with what people ask for: propose ideas or vote for them in the [issues](https://github.com/x-bnc/xbnc/issues).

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
