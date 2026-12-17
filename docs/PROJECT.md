# Project

*Part of the xBNC 1.1.7 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.7, published on 16 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

A security release: it fixes the points of an outside review of 1.1.6. Updating from 1.1.6 needs nothing special; read *Changed* if a user who is not an administrator connects a network to this machine or its local network.

### Security

- **Wrong two-step codes have their own limit per account** (10 by default) that no address skips, known or not, and a password login over IRC on an account with two-step verification no longer clears the address's failures: alternating IRC logins and panel attempts can no longer guess the code. If the account cannot be read, the administration commands over IRC are refused instead of allowed.
- **Connections to internal addresses only for administrators.** A network, a backup server or a certificate check pointing to this machine or its local network (127.0.0.1, 10.x, 192.168.x, fe80::, fc00::…) is refused for users who are not administrators, so xBNC cannot be used to reach internal services. It is checked when saving (panel, API and `*status addnetwork` / `addserver`) and again when connecting, after resolving the name. IPv6 addresses that carry an IPv4 address (NAT64, 6to4, Teredo, `::a.b.c.d`) are checked by that address, and 198.18.0.0/15 and 240.0.0.0/4 count as internal too. `[limits] private_networks = true` in `xbnc.toml` allows it for everyone.
- **Sign-in limits.** IPv6 addresses are counted by their /64 block, and each account has its own limit (10 times the per-IP one), so attempts spread over many addresses also stop. The account limit only stops addresses that have not signed in to the account in the last 30 days: failing on purpose cannot lock its owner out, client certificates are never affected, and the attempts it refuses do not count against the address. Wrong two-step codes count for the IP and for the account. *Security → Blocked IPs* shows IPv6 blocks as `/64` and unblocks them.
- **Two-step codes work only once** and are compared in constant time.
- **Administration commands over IRC with two-step verification.** IRC has no second step, so on an account with two-step verification the administration commands of `*status`, and adding servers at internal addresses, need a sign-in with a client certificate (CertFP or SASL EXTERNAL); with a password alone they answer that the panel must be used. The panel chat counts as a full sign-in. Signing in with OpenID Connect does not ask for xBNC's own code: require the second step in the provider.
- **OpenID Connect.** The provider's e-mail is only used when it is marked as verified; `link_existing` only links an account of exactly the same user name (never one taken from the e-mail) and never a moderator or an administrator; the provider's keys are read again at most once a minute.
- **Logs and raw capture.** `IDENTIFY`, `LOGIN`, `AUTH`, `REGISTER` and `VERIFY`, and messages to the short names of services (`NS`, `CS`, `MS`, `HS`, `OS`, `BS`…), are masked at every level and in a network's raw capture.
- **Dependencies.** `serde_json` and related crates updated to versions without security advisories; the automatic checks run `cargo audit` on every change. The panel's build tool (vite 8.4.4) is updated too: its advisory only affected the development server (`npm run dev`) open to the network, never the panel users get.

### Changed

- The C SDK's `Makefile` builds the official plugins byte for byte as they ship in the catalogue, so anyone can check that they come from their source.
- A user who is not an administrator and has a network pointing to this machine or its local network can no longer connect it. An administrator can connect it, or turn on `[limits] private_networks = true`.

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
