# Status of version 1.1.12

Version 1.1.12 is an update of 1.1.0, the second **stable** version of xBNC, after a full review of 1.1.11 against the IRC and IRCv3 documentation: messages to several targets, read markers with each join, client-only tags, and smaller details of the specifications. In version 1.1.11, IRC clients and their scripts got the network's own welcome (real server name and version, user modes, who set the topic, full masks with `userhost-in-names`), as if they were connected to it directly, followed the nick after a reconnection, and TAGMSG no longer comes back as `421 Unknown command`; it was tested with irssi, WeeChat, EPIC5, HexChat and what mIRC sends, against eight IRC servers. Version 1.1.10 made *Update now* in the panel work on Ubuntu, Debian and every system that mounts `/run` with `noexec` (also when updating from 1.1.8 or 1.1.9), every GitHub Actions step is pinned to its exact commit, and a version is only published when CodeQL, Dependabot and secret scanning report no open alert. Version 1.1.9 brought again the ready-made programs, now built by GitHub, so updating never builds on x86_64 or ARM, also when the .zip is unpacked over an earlier folder. Version 1.1.8 brought connections to IRC servers that try every address of a server with its own time limit and say what happened with each one, a local address (bindhost) of one family that falls back to the other, updates from the panel also on installations made with `install.sh` (only releases signed with the release key), a notice to administrators when a new version is out, releases built by GitHub from their tag with a provenance attestation, and *Your account* and *Settings* in sections that open and close. Version 1.1.7 fixed the points of an outside security review of 1.1.6 (connections to internal addresses only for administrators, sign-in limits per IPv6 /64 block and per account, one-time two-step codes, stricter OpenID Connect linking, administration commands over IRC with two-step verification, more masking in the logs) and updated dependencies with security advisories. Version 1.1.6 put the `*status` commands that configure a network and the bouncer in the web panel (local address, backup servers, trusted certificates, channel state and order, module restarts, bulk history deletion, notice to every user, message of the day and moving a network). Version 1.1.5 turned on the official plugin catalogue for everyone. Version 1.1.4 brought the ready-made program for 64-bit ARM (Raspberry Pi), idents set up on their own and “away since”. Version 1.1.3 made networks show the ident each user set, and 1.1.2 fixed the Docker image and the remaining automatic checks on GitHub. Version 1.1.1 brought every IRC command to the panel chat and help with Gmail and other e-mail providers. Version 1.1.0 added password reset by e-mail, the mail server set from the panel, finer notifications (keywords, do not disturb, WhatsApp), DNS blocklists, SASL SCRAM-SHA-256, sign-in with IRC client certificates and a better panel chat, on top of everything in 1.0.0. Everything is covered by automatic tests and checked on real networks before it is published. What is still left needs people outside the project: an external security audit.

This page lists what is included, how it was checked and the known limits. The test plan for real networks, which version 1.0.0 passed, is in [testenv/real/PLAN.md](../testenv/real/PLAN.md).

## What is included

| Area | Status | Detail |
| --- | --- | --- |
| IRC engine | Complete | Own parser with IRCv3 tags, verified TLS 1.2/1.3, CAP 302, SASL SCRAM-SHA-256, PLAIN and EXTERNAL, reconnection with growing delays, flood protection towards the server, casemapping and ISUPPORT. A line that is not UTF-8 is decoded as Windows-1252. |
| IRCv3 with the server | Complete | `server-time`, `message-tags`, `sasl`, `multi-prefix`, `extended-join`, `away-notify`, `account-notify`, `account-tag`, `chghost`, `userhost-in-names`, `invite-notify`, `setname` and `cap-notify`. |
| IRCv3 with the clients | Complete | The above plus `echo-message`, `batch`, `draft/chathistory`, `draft/event-playback`, `draft/read-marker` and `soju.im/bouncer-networks`. Each client only gets what it asked for; a classic client sees plain old IRC. |
| Bouncer | Complete | Several networks and devices, sync between devices, playback without duplicates per device, web chat in the panel, mentions and notifications (push, Telegram, WhatsApp, Discord, e-mail and webhook) with keywords, do not disturb hours, muted conversations and sign-in notices. |
| Modules | 24 | The 14 of version 0.4 plus the 10 of 1.0: services login, invite and unban, character encoding, detached channels, hiding flooding channels, removing colours, getting op back, FiSH encryption, ignore and scheduled tasks. |
| Plugins | 18 official | Sandboxed WebAssembly with permissions (sending, presence, timer, web access only to the sites the administrator approves), CPU and memory limits, a catalogue signed with Ed25519, development mode and SDKs for C and Rust. |
| IRC commands | Complete | `/msg *status` with 64 commands, grouped and in bold, `help <command>` with an example, and other bouncers' command names as aliases: backup servers with automatic switching, trusted certificates, vhost, disabled and ordered channels, history, modules and administration (users, traffic, notices to everyone, message of the day, restart and shutdown). |
| Languages | Complete | Translation files (`locales/`): English (the base) and Spanish included; any other language is added with a file, without rebuilding, and checked with `xbncd locales check`. See [TRANSLATING.md](../TRANSLATING.md). |
| Panel and API | Complete | Panel in English, Spanish and the installed languages, light and dark themes, phone. REST API `/api/v1` with OpenAPI 3.1, scoped tokens, WebSocket and Prometheus metrics. |
| Users and access | Complete | Five roles, quotas of networks, devices and history, Argon2id, two-step verification, passkeys, OpenID Connect and LDAP, password reset by e-mail and invitations, IRC client certificates (CertFP) and DNS blocklists. |
| Data | Complete | SQLite or PostgreSQL, active/standby high availability, backups from the panel, per-channel retention, full-text search (and by pieces of words), per-user time zone. |
| Migration | Complete | From another bouncer: users, networks, channels, equivalent modules and logs, with time zone and daylight saving time. |
| Installation | Complete | From GitHub with `git clone` and `scripts/install.sh`, without editing files: a clean clone of a published version downloads the ready-made program of that release (checked against its SHA256SUMS), and otherwise the installer builds the program on any Linux with systemd (`scripts/prereqs.sh` installs the build tools and Rust; it needs about 2 GB of memory counting swap and 3 GB of disk). The .zip of each release brings the ready-made programs that GitHub builds from the release tag for x86_64 and ARM (glibc 2.28 or later), with their checksums; the installer uses the one for the machine without building. IP or domain, own certificate or Let's Encrypt, optional Nginx, firewall and systemd. |
| Documentation | Complete | The wiki (a separate website, in English and Spanish), the documentation in `docs/` in English and in `docs/es/` in Spanish (generated from the wiki), `README.md`, `CHANGELOG.md`, `SECURITY.md`, `TRANSLATING.md` and the test plan. |
| Tests on real networks | Done for 1.0.0; 1.1.0 is checked with its test list before it is published | The whole test plan (`testenv/real/PLAN.md`) on real networks with NickServ, X, Q and without services. Problems can be reported with the test report of the panel (*Your account → Test report*). |
| External audit | **In progress** | An outside review of 1.1.6 found the points that 1.1.7 fixes, each with its test. A complete audit still has to be done by someone outside the project. |

## How it was checked

- **More than 300 automatic tests**, which pass with SQLite and with PostgreSQL: protocol, units, the API against a real bouncer, IRC end to end, every `*status` command, switching to a backup server, the trusted certificate (with a real TLS handshake), upgrading the database, modules and plugins against a simulated IRC server, panel and SSO. One more (`real_ircd`) only runs against a real IRC server; CI runs it against Ergo, InspIRCd, UnrealIRCd, Solanum and miniircd. The details are in [TESTING.md](TESTING.md).
- **Manual tests on a real IRC server (InspIRCd)** with xBNC and several clients: official plugins; the modules of 1.0 (character encoding, removing colours, FiSH in both directions, ignore, detached channels, getting op back, scheduled tasks); earlier modules (auto op, aliases, watch words, rejoin after a kick, away); IRCv3 towards the clients; the help and the `*status` commands in Spanish and in English, including `shutdown`.
- **Outside security review of 1.1.6.** Every point was checked against the code and fixed in 1.1.7 with an automatic test; dependencies are checked against the RustSec advisories (`cargo audit`) on every change.
- **Internal security review** of the new code of 1.0. It fixed three points before publishing:
  - on networks without services the password is never sent to whoever uses the nick “NickServ”;
  - the FiSH key exchange has a limit of requests and of stored keys;
  - decrypted text cannot break lines.
- **Hidden host on a real IRC server**: InspIRCd with cloaking and `/mode $nick +x` in the commands on connect; the other users of the channel see xBNC join only with the hidden host.
- **Continuous fuzzing** of the IRC parser, DCC, the importer, search, the manifests and the execution of plugins.
- **Panel** checked in Chrome in the light and dark themes and on the phone, with no errors in the console, an automatic check that no translation is missing, and `testenv/ui/language_check.py`, which checks in a real browser every way of changing the language.
- The .zip is unpacked, built and its tests pass from scratch.

## Known limits

**Tested on real networks** with the whole test plan before declaring it stable: the installer on x86_64 and on ARM (Raspberry Pi) with real systemd; TLS and SASL (PLAIN, and EXTERNAL with a client certificate generated in the panel); login with the services (X, NickServ, Q, AuthServ) and invite and unban; the modules and the official plugins, including the ones with web access; FiSH against HexChat in channels and in private (with DH1080 key exchange); DCC sending and receiving through xBNC; the importer. What came up was fixed before publishing it.

**Not done yet:**

- An external security audit: it has to be done by someone outside the project.
- A load test on dedicated hardware: the current measurement is 2,000 users on 2 vCPU with everything on the same machine (see [PERFORMANCE.md](PERFORMANCE.md)).

**Design limits:**

- **Some networks with X or Q do not offer TLS.** The connection goes through port 6667 unencrypted, and the X password travels in clear text to the server, as with any client.
- **FiSH is old cryptography** (Blowfish, without integrity): it protects from the servers and from casual logs; it is no replacement for end-to-end encryption. Decrypted messages are stored in your xBNC history like the rest.
- Some clients do not send commands they do not know: to use an alias in them you have to type `/quote name`.
- DCC between a client that only uses IPv6 and one that only uses IPv4 is not translated. If the connection to the network is IPv6, offers announce the server's public IPv4.
- Search by pieces of words is only used when there are no whole-word matches.
- If the process stops abruptly, up to about 5 seconds of history may be repeated.
- In a language added as a file, the replies of the official plugins come in English (they speak English and Spanish).
- No `.deb` or `.rpm` packages and no ready-made Docker image are published: xBNC is installed from the source code with `git clone` and `scripts/install.sh` (or from the .zip of a release, which brings the ready-made program for x86_64 and ARM), or with `docker compose up -d --build`, which builds the image from the source (see [INSTALL.md](INSTALL.md)).

## Next step

1. Version 1.1.0: see the [roadmap](PROJECT.md#roadmap).
2. An external security audit.
