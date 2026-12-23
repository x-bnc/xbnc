# Project

*Part of the xBNC 1.1.10 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

- [What's new](#changelog)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support)
- [Security policy](#security-policy)
- [Licence](#license)

<a id="changelog"></a>

## What's new

xBNC 1.1.10, published on 23 December 2026. These are the notes of this version, the same as in the release on GitHub. The full history is in [CHANGELOG.md](https://github.com/x-bnc/xbnc/blob/main/CHANGELOG.md), and every version with its download in [Releases](https://github.com/x-bnc/xbnc/releases).

"Update now" in the panel now works when updating from 1.1.8 or 1.1.9 on Ubuntu, Debian and every other system, and a security hardening after a full review of the 106 open GitHub code-scanning (CodeQL) alerts. None was a leaked key or a flaw that could be used against an installed xBNC; the real improvements are below, and the rest were closed on GitHub as false positives, each with its written reason.

### Fixed

- **"Update now" in the panel failed on Ubuntu and Debian** with "The ready-made binary does not run on this system": the panel unpacks the release in `/run`, which these systems mount `noexec`, so the program in `bin/` could not run there (and neither could `scripts/backup.sh`). Now the checked program is copied to `/var/cache/xbnc` and run from there, downloads also go there instead of `/tmp`, and `update.sh` runs its helper scripts through `bash`. Tested on a real `noexec` mount, with regression tests. Until this version, update from 1.1.8 with `scripts/update.sh` as always (it is not affected).
- **A failed start during an update now always goes back** to the previous version and its database: if `systemctl start` itself failed, `update.sh` stopped half done with xBNC stopped. Tested end to end, also from the panel.
- **Installing and updating are tested end to end in CI before every version is published** (`testenv/e2e/run.sh`, on the `release/vX.Y.Z` branch): *Update now* from the last two published versions with `/run` mounted `noexec`, going back when the new program does not start, `unzip -o` over an older folder and a fresh install, with the real `.zip`. With 1.1.9 these tests fail exactly as the reported problem did.

### Security

- **GitHub Actions are pinned to their exact commit** (with the version in a comment) in every workflow, instead of a movable tag such as `@v7`: a compromised or moved tag of a third-party action can no longer run code in the checks or in the release builds. Dependabot keeps them up to date.
- **The CI and fuzzing workflows get a read-only token** (`permissions: contents: read`); only the jobs that need more ask for it, as the release workflow already did.
- **Panel: IRCv3 message tags from the server are kept in a `Map`**, so no tag name (not even `__proto__`) can change how the panel's objects behave, whatever an IRC server sends. With a regression test.
- **CodeQL no longer analyses test code, fuzz targets and examples** (`.github/codeql/codeql-config.yml`), which use fixed keys on purpose; the program's code is still analysed in full with the security-extended queries.
- **CodeQL also runs on the release branch**, so `xbnc-admin` (1.3.0) refuses to publish a version while CodeQL, Dependabot or secret scanning report an open alert for that code.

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
