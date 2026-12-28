# Changelog

Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning follows [SemVer](https://semver.org/).

## [1.1.12] - 2026-12-25

A full review of 1.1.11 against the IRC and IRCv3 documentation. No security problem was found; these are the IRC details it found, each with a regression test that fails with 1.1.11.

### Fixed

- **A message to several targets** (`/msg #a,#b hello`) reached the network well, but the user's other devices, the history and the read marker showed it as one conversation called "#a,#b". Each target is now its own conversation. With encryption on, each target is sent separately with its own key.
- **Read markers** (`draft/read-marker`, used by Goguma and gamja): each channel's marker now comes after its JOIN and before the end of the user list, as the specification requires, also when joining a channel and with `*` when there is none. `MARKREAD *` and lists of targets are refused.
- **Client-only tags** (such as `+draft/reply`, a reply to a message) now reach the network with PRIVMSG and NOTICE when it supports `message-tags`, as the specification requires. More than 4094 bytes of tags is refused with `417`, never cut.
- **Capability replies after logging in** (`CAP LIST`, `CAP REQ`…) carry the nick instead of `*`.
- **SASL again after logging in** answers `907` (already logged in) instead of `904`.
- **The channel type** (secret `@`, private `*`) follows `MODE +s`/`+p` for devices that connect later.
- **A device that connects while the network is reconnecting** no longer makes another device miss the new nick.
- **C plugin SDK:** very long numbers (`u_atoi`, `xbnc_int`, `u_num_round`) stop at the largest value instead of overflowing, and durations over ten years are refused. Found by fuzzing the SDK helpers with sanitizers. The official plugins behave the same.

### Tests

- CI runs InspIRCd with its own configuration: the Docker image limits connections from one address, which the tests make several of. The tests against real servers run one at a time, and a refused connection shows the server's reason.

## [1.1.11] - 2026-12-24

IRC clients and their scripts see the network as if they were connected to it directly: the network's own welcome, with the real server name and version, as the modern IRC documentation (modern.ircdocs.horse) describes it.

### Fixed

- **Clients got xBNC's welcome instead of the network's** (001 to 004): the server name was xBNC's address and the version was xBNC's, so scripts that read the server (`$server` in mIRC) or match the server software (for example `ircu2.*` or `snircd`) did not work. Now a client that connects gets the network's own 001 to 004, its ISUPPORT, its user count (LUSERS) and its MOTD, all with the real server name, and then a notice from `*status` with xBNC's name and version. Before the network has connected for the first time, xBNC's welcome is sent as before.
- **Your user modes** (for example `+ix`) are sent when a client connects (RPL_UMODEIS 221), and follow every change.
- **Who set the topic and when** (RPL_TOPICWHOTIME 333) is sent with the topic when a client connects.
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

## [1.1.10] - 2026-12-23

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

## [1.1.9] - 2026-12-21

Updating is fast again: the release .zip brings the ready-made programs, built by GitHub, as up to 1.1.7, so installing and updating never build on x86_64 or ARM, also when the .zip is unpacked over the folder of an earlier version. Releases are also published faster. Updating from 1.1.8: *Settings → Updates → Update now*, or `update.sh` as always.

### Fixed

- **Updating from 1.1.7 to 1.1.8 built xBNC from the source** (installing Rust, which takes very long on a Raspberry Pi) when the new .zip was unpacked over the folder of the earlier one: `bin/` kept the program of 1.1.7, `update.sh` rightly refused it because it did not match the checksums of 1.1.8, and then built instead of downloading the right one. Now the .zip brings the programs again, and if `bin/` ever has one that does not match, the right one is downloaded from the release and checked, instead of building.

### Changed

- The release .zip brings in `bin/` the programs for x86_64 and ARM (glibc 2.28), built by GitHub from the release tag with a provenance attestation, and their checksums, as `bin/SHA256SUMS`.
- The release workflow builds both programs at the same time, installs `cargo-zigbuild` ready-made (fixed versions and checksums) and does not run the tests again: it only publishes a tag whose commit passed CI.
- CI also runs on the `release/vX.Y.Z` branches: `xbnc-admin` pushes a version there first and moves it to `main` only when every check passes.
- The update commands in the release notes and in the panel use `unzip -o`, which replaces the files of the earlier version without asking.
- Tests: UnrealIRCd 6.2.8 and later need a TLS port and refuse cloak keys with `cloak_none`, so the test configuration was updated; the plugin tests no longer depend on having Internet access.

## [1.1.8] - 2026-12-18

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

- **Releases are built by GitHub from the tag** (`.github/workflows/release.yml`, on every `vX.Y.Z` tag): the programs for x86_64 and ARM (glibc 2.28), the .zip, `SHA256SUMS` and a build provenance attestation (`gh attestation verify xbnc-1.1.8.zip --repo x-bnc/xbnc`), signed when the release key is set. The same tag always gives the same .zip.
- The .zip no longer brings the programs: `bin/SHA256SUMS` holds their checksums, and the installer and `update.sh` download the one for the machine from the release and use it only if it matches (it is kept in `/var/cache/xbnc`). On other machines, or if it cannot be downloaded, they build it as before.
- The release notes on GitHub are in English and Spanish and explain how to install, how to update from an earlier version and how to check the download.
- `uninstall.sh` also removes the update helper.

## [1.1.7] - 2026-12-16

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

## [1.1.6] - 2026-12-15

The `*status` commands that configure a network and the bouncer, now also in the web panel. Updating from 1.1.5 needs nothing special.

### Added

- **Local address (bind host) in the panel.** *Network → Configuration → Local address*: an IP address of this server or a host name that points to one; empty uses the usual address. xBNC checks it before saving, as `*status setbindhost` does, and shows the address in use. The default for all of a user's networks (`setuserbindhost`) is in *Users → Edit*. Administrators only.
- **Backup servers.** *Network → Configuration → Servers*: add or remove servers that xBNC tries in turn when the main one does not answer, each with its port, TLS and password, and reconnect to any of them (`*status addserver`, `delserver`, `jump`).
- **Trusted certificates.** For a server whose certificate does not validate (self-signed, expired): *Read the certificate* shows its SHA-256 fingerprint and *Trust this certificate* accepts exactly that one, or paste a fingerprint (`*status addfingerprint`, `delfingerprint`).
- **Channels.** In *Network → Channels*: turn a saved channel off without forgetting it (`disablechan` / `enablechan`), hide it from the IRC clients while it keeps recording (`detach` / `attach`), and change the order with the arrows (`movechan`).
- **Restart a module or plugin** on a network with its button in *Modules* (`*status reloadmod`).
- **Delete history in bulk**: every channel, every private conversation or everything (`clearallchannelbuffers`, `clearallquerybuffers`, `clearallbuffers`).
- **Administration**: a notice to every connected user and the message of the day in *Settings* (`*status broadcast`, `setmotd`, `clearmotd`), and *Move to another user* in a network's configuration (`movenetwork`).
- The API has the same routes, documented in `docs/openapi.json`.

## [1.1.5] - 2026-12-09

A patch release. Updating from 1.1.4 needs nothing special.

### Added

- **The official plugin catalogue is on for everyone.** xBNC comes with the catalogue's address and public key, so *Plugins → Catalog* lists the plugins of [xbnc-plugins](https://x-bnc.github.io/xbnc-plugins/) and keeps them updated without editing `xbnc.toml`. `[catalog] enabled = false` turns it off; a `[catalog]` with `url` and `public_key` still uses another catalogue, and the lines added for 1.1.4 keep working.
- **Notice of new plugins.** A number next to *Plugins* in the menu says how many plugins in the catalogue are new or have a new version; the catalogue marks them and the number goes away once it is opened.
- **Support the project:** donations with PayPal, on the website, in the wiki, in the README and with a small link in the panel footer.
- `*status setbindhost` and `setuserbindhost` also take a host name of this server (for example `setbindhost bnc.example.org`), not only an IP address. The name is resolved on every connection, and with both an IPv4 and an IPv6 address each server uses the one of its family.
- Wiki: a guide to IPv6 (xBNC listening on IPv6, the AAAA record, reverse DNS and ident over IPv6).

### Changed

- `update.sh` sets up idents like the installer: it installs oidentd if it is missing, or uses the one already there. `--no-ident` skips it.
- Saved secrets in *Notifications* (Telegram bot token, WhatsApp token, mail password) show as an empty field with their last characters, so pasting a new one replaces it whole instead of being added to the old one.

### Fixed

- Wiki: the catalogue signature is published as `index.json.sig`, not `index.sig`.

## [1.1.4] - 2026-12-04

A patch release. Updating from 1.1.3 needs nothing special.

### Added

- **Away since when.** The automatic away module can add when you left to the away message, in the time zone of your account: “Away (since 12/03/2026 6:25 PM CET)”. Month/day/year by default, or day/month/year (03/12/2026 18:25). Off by default.
- **Ready-made program for 64-bit ARM** (Raspberry Pi 3, 4, 5 and Zero 2 with the 64-bit system, ARM VPS) in the .zip, next to the x86_64 one. Installing and updating on those machines no longer builds xBNC: it takes seconds, as on a PC or a VPS.
- **Download button** on the website, always pointing at the latest published version.
- Wiki, beginner guides: a verified certificate (from the IP to a domain), your own host with reverse DNS, and what to check when your IRC client cannot connect.

### Changed

- **Idents are set up on their own.** The installer sets up oidentd (it installs it if it is missing, or sets up the one already there) so each network shows the ident set for it, without the `~`; `--no-ident` skips it. `update.sh` turns it on when oidentd is installed.
- The GitHub Sponsors section is hidden until the other ways to support the project are ready.

### Fixed

- `scripts/ident.sh` stopped with “Another program answers on port 113” when oidentd is started by its systemd socket (systemd holds the port for it).

## [1.1.3] - 2026-12-03

A patch release: networks show the ident each user set, without the `~`, on servers with oidentd. Updating from 1.1.2 needs nothing special; ident stays off until you turn it on.

### Fixed

- With oidentd on the server, every connection showed the ident `xbnc` (the system user xBNC runs as) instead of the one set for the network. With ident on, xBNC tells oidentd the ident of each connection, so networks show `luis@…` without the `~`. Turn it on with `sudo ./scripts/ident.sh` (or `--ident` in the installer): it installs oidentd if it is missing, keeps the one you have, and changes only what it needs, with a copy of every file. `sudo ./scripts/ident.sh --off` leaves everything as it was. `update.sh` points to it when it finds oidentd.
- `install.sh --reconfigure` keeps the `[ident]` section.

## [1.1.2] - 2026-12-02

A patch release that fixes the remaining automatic checks on GitHub. Updating from 1.1.1 needs nothing special.

### Fixed

- The Docker image builds again: the translations and the bundled example plugins were missing from it.
- The panel translates the errors of the profile photo (too large, wrong type, damaged…), which were shown in English.
- Automatic checks on GitHub: the text check of the panel, the tests against recent UnrealIRCd (it now needs a cloaking module) and a wait too short for busy CI machines.

## [1.1.1] - 2026-12-01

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

## [1.1.0] - 2026-11-24

Password reset by e-mail, the mail server set from the panel, finer notifications (keywords, do not disturb, WhatsApp), DNS blocklists, SASL SCRAM-SHA-256, sign-in with IRC client certificates and a better panel chat. Updating from 1.0.0 needs nothing special: `update.sh` upgrades the database and goes back on its own if something fails.

### Added

- Panel chat: clicking a person in the channel opens their options: private message and, for channel operators, give or take op and voice, kick, kick with a message and kick + ban (the reason is asked first; the ban uses `*!*@host` when the host is known). Halfops get voice, kick and ban. The member list follows mode changes live and shows every status (`@+`).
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

- The network wizard is organised by services (SASL, NickServ, X, Q and AuthServ) instead of a list of networks: you choose how the network identifies you and type its server. Networks already added do not change.
- Installer and updates in a git clone: `git pull && sudo ./scripts/update.sh` now uses the program that matches the sources. A local build older than the sources is rebuilt instead of reused, and an up-to-date build is preferred to the ready-made one in `bin/` when it is newer.
- A clean git clone exactly on a release tag downloads the official release program for the machine (x86_64 or ARM) instead of building it, after checking it against the release `SHA256SUMS` and its version. A clone with local changes, on another commit or from another origin is built as before. The download is kept in `/var/cache/xbnc`.
- `--reconfigure` keeps the current ports (one port, or the panel and IRC ports) as the defaults of the questions, instead of the factory ones.
- The plain-text IRC port (`--plain-port`) is checked like the others: if it is in use or equal to another xBNC port, the installer offers the next free one (or turning it off) instead of writing a configuration that would not start.
- The summary at the end of the installer shows the local network address only when it is a private one, and the router note only when the address is private.
- The installer and `update.sh` no longer use a ready-made binary in `bin/` that is not of the version being installed (an old `.zip` folder updated with git), so a newer version can never be replaced by an older program.
- Update notices check the official repository (`x-bnc/xbnc`) when no repository is configured, so they work out of the box.
- The API description served at `/api/openapi.json` always carries the running version, and documents every new route.
- Database schema 14 (recovery e-mail, reset and invitation links, client certificates); it is updated automatically, and `update.sh` restores the previous database if the new version does not start.
- Panel chat scrolling: new messages no longer move the view while you read older ones (a "New messages" button takes you down), only the message box scrolls, loading earlier messages keeps your place, and channels with thousands of people stay smooth.
- *System* on the Home page: the meters show the average of the last two minutes, the peak and the total since xBNC started, instead of the last 2-second sample (which read 0 most of the time on a quiet bouncer). Messages are counted per minute, small values show as "<1 B/s" instead of 0, and the panel chat counts as client traffic.

### Fixed

- Changes made from the panel or the CLI (a profile photo, settings, networks, users) are written to disk at once (SQLite `synchronous=FULL`), so they survive the machine being switched off right away, such as a virtual machine stopped from its host. The message history keeps its batched writes, so performance does not change.
- The profile photo did not show right after signing in (it came back after reloading or changing the language): the sign-in answer now carries it, like the rest of the session.
- E-mails with accents (Spanish texts): the subject is encoded as the standard asks (RFC 2047) and the text is sent in UTF-8 base64, so "sesión" no longer shows as "sesiÃ³n" in mail programs.
- PostgreSQL: moving the read marker of a conversation a second time failed ("column reference ts is ambiguous"), so what was read on one device was not kept for the others. SQLite was not affected.
- The CPU figure read close to 0 with more than one panel open (each one restarted the measurement), and memory was under-reported on machines with pages larger than 4 KiB, such as the Raspberry Pi 5.

## [1.0.0] - 2026-11-21

First complete version and the first stable one, tested on real networks with the whole test plan (`testenv/real/PLAN.md`).

### Added

- One port for the panel and IRC (`[web] shared = true`, installer `--single-port N`): browsers get the panel and IRC clients the bouncer, with the same certificate; plain `http://` is sent to `https://`, and an IRC client without SSL is told to turn it on.
- The installer asks for the ports (one for everything, or one for the panel and one for IRC), refuses ports that browsers will not open (6667, 6697…) and ports in use, and refuses port options that an existing configuration would not apply (without `--reconfigure`).
- DCC ports: the installer writes `[dcc] ports = "50000-50100"` and opens them in the firewall (`--dcc-ports A-B|off`).
- Let's Encrypt by DNS for machines without port 80 (`--dns cloudflare|digitalocean|ovh|linode|rfc2136 --dns-credentials FILE`, or asked in the installer).
- Profile photos in *Your account*: cropped to 256×256 in the browser, stored by xBNC after checking the real format (PNG, JPEG or WebP, at most 256 KB and 1024×1024), shown in the panel to the user and the administrators (`PUT/DELETE /api/v1/me/avatar`, `GET/DELETE /api/v1/users/{id}/avatar`).
- The version appears everywhere as `xBNC v1.0.0 - https://xbnc.org` (panel, sign-in, IRC welcome, `/msg *status version`), taken from the version of the code: it is also the default CTCP VERSION reply (it can be changed in the CTCP module; `{version}` is replaced by the running version) and the QUIT message xBNC sends when it leaves a network (disconnect, reconnect, network turned off, shutdown).
- Official signed plugin catalogue: when its key is set, xBNC checks it once a day and updates the installed plugins that have a newer version there, after checking the Ed25519 signature and each SHA-256.
- Installation without installing anything first: the .zip brings the program ready-made for x86_64 in `bin/` (it runs on any distribution from 2019 on, glibc 2.28 or later, and is checked against `bin/SHA256SUMS` before use). On other machines, or with `--build`, the installer runs the new `scripts/prereqs.sh`, which installs the build tools with the system's package manager (apt, dnf, yum, pacman, zypper or apk) and Rust with rustup, and builds the program as the owner of the source folder, never as root. It warns when there is not enough memory or disk to build. `update.sh` takes the program the same way. `prereqs.sh --check` says what is missing without installing anything.
- The installer speaks the language chosen for the installation, and English is the default. In a terminal it asks first, with a menu of the language files (`locales/*.json`); `--language CODE` chooses it without asking. That language becomes xBNC's default language, and a language that is not built in is installed in `/etc/xbnc/locales`. The texts of the installer, `prereqs.sh` and `update.sh` are in a new `installer` section of the language files, so translating xBNC into a language translates its installer too. They are read with bash and awk only, and `xbncd locales check` checks them like the other texts.
- The official logo in the panel (sign-in page, side menu and phone header, with dark letters on the light theme and white ones on the dark theme), as the icon of the panel, of the browser tab and of the app installed on a phone, in the wiki, on the website and in the README.
- The documentation in Spanish in `docs/es/`, generated from the Spanish wiki like the English one in `docs/`.
- `/msg *status joinnow`: joins the waiting channels at once, without waiting for the hidden host.
- Ten new modules:
  - Services login: X with Login on Connect, NickServ, Q and AuthServ, waiting for the hidden host before joining channels, and nick recovery.
  - Invite and unban with X, ChanServ or Q.
  - Character encoding (Latin-1 and Windows-1252).
  - Detached channels (`/quote DETACH #channel`).
  - Hide flooding channels.
  - Strip colours.
  - Get op back when left alone.
  - FiSH encryption (ECB and CBC) with DH1080 key exchange (`/msg *crypt`).
  - Ignore, with SILENCE where the network has it (`/msg *ignore`).
  - Scheduled tasks in your time zone.
- Ten new official plugins: trivia, greetings, link titles, factoids, weather, RSS/Atom news, karma, quotes, bad words and games (hangman, magic 8 ball and rock-paper-scissors).
- IRCv3 with the server: `multi-prefix`, `extended-join`, `away-notify`, `account-notify`, `account-tag`, `chghost`, `userhost-in-names`, `invite-notify`, `setname` and `cap-notify`. They are offered to clients too, and clients that do not ask for them receive the usual messages.
- Time zone per user (Your account): log files and scheduled tasks in your local time.
- Test report (Your account and `GET /api/v1/diagnostics`): capabilities, ISUPPORT and login state of each network, without passwords or messages.
- Security policy (`SECURITY.md`) and real-network test plan (`testenv/real/PLAN.md`).
- Complete documentation in English in `docs/` (installation, clients, networks, commands, panel, modules, plugins, security, configuration, administration, data, API, architecture, threat model, performance, testing and common problems), generated from the English wiki, plus `docs/STATUS.md`. README, CONTRIBUTING, SECURITY and the test plan in English, and a “Test report” template for GitHub issues.
- Network wizard: networks with X use port 6667 without TLS when the network does not offer it.
- Secret module settings (passwords and keys) are stored encrypted and the panel never shows them again.
- Plugins can ask for timer events every 5 to 60 seconds (`timer_secs`).
- Complete `*status`, with 64 commands:
  - Help grouped in sections, with the command names in bold and aligned columns, in English and Spanish. It shows only what your account can use. `help <command>` explains one with an example, and `help <word>` searches.
  - The names used by other bouncers are accepted too (`ListChans`, `ListMods`, `AddTrustedServerFingerprint`…), not case-sensitive.
  - Backup servers per network (`addserver`, `delserver`, `servers`, `jump server`). If a server fails, xBNC tries the next one straight away.
  - Trusted server certificates by their SHA-256 fingerprint (`addfingerprint`), for networks with a self-signed certificate.
  - Local address (vhost) per network and per user (`setbindhost`, `setuserbindhost`), administrators only.
  - Disabled channels that stay saved (`disablechan`, `enablechan`) and joining order (`movechan`, `swapchans`). Also `nicks`, `topics`, and `attach` and `detach` with wildcards.
  - History: `playbuffer`, `clearbuffer` with wildcards, `clearallbuffers`, `clearallchannelbuffers`, `clearallquerybuffers` and `setbuffer`.
  - `addnetwork` and `delnetwork` (with confirmation), `availmods`, `reloadmod` and `uptime`.
  - Administration: `users`, `allnetworks`, `clients <user>`, `traffic`, `broadcast`, `movenetwork`, `rehash`, `listports`, the server's message of the day (`setmotd`, `addmotd`, `clearmotd`, `showmotd`), `restart` and `shutdown`.
- The panel marks disabled channels.
- Translations in files: every text of xBNC (panel, sign-in page, IRC messages, `*status` help, modules) lives in `locales/<code>.json`, with English as the base and Spanish included.
  - A new language is added by copying its file to `/etc/xbnc/locales/` (`locales_dir` in xbnc.toml or `XBNC_LOCALES_DIR`), without rebuilding, and it appears in every language selector and in `/msg *status language`. It is read at start and on reload (`systemctl reload` or `/msg *status rehash`).
  - Whatever a translation lacks is shown in English. Texts with line breaks, control characters or placeholders different from English are ignored.
  - `xbncd locales check` checks a file (what is missing, what is extra, placeholders and bold tags) and `xbncd locales list` shows the installed languages with their share translated.
  - `TRANSLATING.md`: guide for translators.
  - Public API `GET /api/v1/i18n` and `GET /api/v1/i18n/{code}`.
- Wiki in English and Spanish at https://xbnc.org/wiki/, a website of its own that anyone can read without installing xBNC: one page per topic (getting started, using xBNC, features, administration, development, reference, help and project), search across all of it, and the project pages (what's new, roadmap, contributing, security policy and licence).
- The 18 official plugins come installed: xBNC installs the missing ones on the first start and after each update, and updates old ones. They stay off on every network until each user turns them on. One uninstalled on purpose does not come back until the next version.

### Fixed

- Weather, link titles and news never answered: the official plugins that go out to the internet were installed without their sites approved, so every request was refused. They come approved now (installations made before are repaired once); a site blocked by an administrator stays blocked.
- News: with more than one feed, only the first one was checked, and every minute instead of every interval. A feed that cannot be read is told to the user once and shown by `/msg *news list`.
- Feed and page titles: numeric entities (`&#8217;`, `&#x2014;`) and CDATA after a line break are decoded.
- Plugin web requests follow up to 3 redirects, only over https and only to approved sites (moved feeds, Wikipedia articles that are redirects).
- Official plugins are replaced by the shipped ones also when the version number is the same but the file has a fix.
- Networks whose services answer to NickServ identify with NickServ: “Automatic” and the network wizard use it, and networks added before with an AuthServ login are sent to NickServ.
- Language: changing it in *Settings* did not apply to someone who had chosen a language on the sign-in page (the panel stayed in that one). Now it is saved and applied when clicked, also to whoever changes it.
- The seen, remind, tell, poll, chanstats and antiflood plugins turned on in 0.8.0 stored “es” as their language and stayed in Spanish after switching to English. On update that old value is cleared and they answer in each user's language.
- Automatic test of the language change in the panel (`testenv/ui/language_check.py`).
- Hidden host: with `/mode $nick +x` in the commands on connect, the channels were joined before the network hid the host, so the real IP showed in every channel. Now no JOIN leaves (the saved channels, those in the commands on connect, a client's own or the rejoins) until the network confirms the hidden host (396). The Services login module with “Hide my IP” behaves the same: if the host is still not hidden after the wait (a failed X login, for example), the channels keep waiting and `*status` explains why, instead of joining with the real IP. New `/msg *status joinnow` joins them anyway.
- IRC login errors say what is wrong and how to fix it, in the server's language: wrong user or password with the right format, the networks of the account when the network does not exist, and how long an address stays blocked and where to unblock it. Copying the example password (“YOUR_PASSWORD”) is explained and no longer counts as a failed attempt, so a client retrying with it no longer blocks the address on IRC and in the panel.
- The panel's blocked-address message says the IP, the minutes left, that a client retrying with a wrong password also counts, and where an administrator lifts the block.
- “Connect your IRC client” shows the real data: the domain or IP given at installation (not the address the panel happens to be opened with), the IRC port, whether the certificate is valid for that name (and if not, how to accept it), and the local network address with the port without SSL when connecting from home. The device name and the password are written in the panel to build the complete server password (the password is not sent or saved). Before, it always said “laptop” and “YOUR_PASSWORD”. The step list for each client no longer runs steps together.
- `xbncd info` shows the address clients use (the configured domain or IP), the local network address, and the server password of every network of every user. The installer's summary explains where to connect from the internet and from the local network.
- The self-signed certificate of a domain installation also covers the machine's local addresses.
- The panel address shown by `xbncd info`, by `xbncd setup-code`, in the log and in the setup code file is the one given at installation (`--ip` or the domain), not the local address the machine reports.
- The installer's summary no longer says that xBNC is running when the service was not started (`--no-start`, or without systemd), and says how to start it.
- `xbncd info`, `setup-code`, `audit`, `check-config`, `locales` and `release` stop quietly when their output goes into `head` or another reader that closes early, instead of printing a "Broken pipe" error with a backtrace.
- The installer installs its packages also on Arch (pacman) and openSUSE (zypper).
- Web chat on the phone: a long channel name is cut with "…" instead of being drawn under your nick, and the network list takes less room.
- Web chat: on the phone and on narrow screens the list of people in the channel starts closed, so the messages have the whole width; it opens with its button. On a computer it starts open, as before.

### Security

- Services login: on networks without NickServ the “Automatic” option never sends the password, because anyone could use that nick; xBNC says so in *status and in the log.
- FiSH encryption: the DH1080 key exchange accepts 5 requests per minute and 100 keys per session, and decrypted text cannot contain line breaks or null characters.

### Changed

- Renaming a network no longer cuts the connection.
- History cursors are saved every 5 seconds instead of 30: much less is repeated after an abrupt stop.
- Search also finds pieces from the middle of a word when there are no whole-word matches.
- `xbncd import --utc-offset` and `import-logs` accept a time zone (`Europe/Madrid`) and apply each day's daylight saving time.
- DCC: if the connection to the network uses IPv6, offers announce the server's public IPv4, which every client understands.
- Lines that are not UTF-8 are decoded as Windows-1252 instead of showing “�”.
- The panel and the server messages are written in English, with Spanish as a translation.
- Saved channels are listed in their joining order instead of alphabetically.
- The release workflow (`.github/workflows/release.yml`), which builds .deb and .rpm packages and container images, only runs when started by hand: xBNC is published as a source .zip with the ready-made program for x86_64.
- The sign-in page uses the xBNC colours (yellow and black) in the light and dark themes, with the xBNC logo and an IRC window of the `#xbnc` channel.
- Every example channel in the panel, the help, the plugins and the documentation is `#xbnc` (and `#xbnc-dev` when a second one is needed).
- The documentation installs from GitHub with `git clone` (the installer builds the program, since the repository does not include `bin/`), with the .zip of a release as the alternative with the ready-made program; after `git pull`, updates use `scripts/update.sh --build`. New in the wiki: a step-by-step guide for beginners and what each script of `scripts/` is for.
- The wiki is no longer inside the app: it is a separate project (`xbnc-wiki`).

## [0.8.1] - 2026-11-11

### Fixed

- Official plugins reviewed on a real IRC network: all of them answer `/msg *plugin` with their help, also work with your own messages and answer in your xBNC language.
  - Dice: `!dado`, `!dados`, `!roll` and `!dice`, also in private, with a clear text (“bob rolls 2 6-sided dice: 3 and 5 (total 8)”).
  - Polls: the vote is confirmed in private, `!vote` without a poll says so, aliases `!encuesta` and `!votar`, and a clear message when the options are missing.
  - Reminders: `!recuerda en 10 minutos …`, `!recuerda 2 horas y 30 minutos …` and `!recuerda a las 18:30 …` (with time zone).
  - Tell: you can leave messages yourself, it knows whether the person is in the channel, and messages are delivered when they join or speak.
  - Auto-replies: whole words (also after ¿ ¡), replies to private messages with the `*` rule, and `/msg *autoresponder test`.
  - Stats: aliases `!estadisticas` and `!top`, and `/msg *chanstats #channel`.
- If a plugin does not answer `/msg *plugin`, xBNC explains what it does and how it is used; the panel shows it under “How to use it”.
- Modules: the network is chosen from a list (works with many networks) and one network's configuration can be copied to the others.
- Development mode: packs the `name.json` you put next to the `.wasm` on its own and turns new plugins on in your networks.
- `scripts/install.sh`: asks whether you want to use a domain, checks the DNS, warns about the router ports and, with `--nginx`, leaves the panel at `https://domain` with Let's Encrypt.
- Nginx example: allows uploading plugins and restoring backups.

### Changed

- Dark theme in black, yellow and grey.
- The version appears everywhere as “xBNC 0.8.1 Made by y2k” (panel, sign-in, `*status version`, CTCP VERSION and IRC welcome), taken from the version it is built with.

## [0.8.0] - 2026-11-10

### Added

- Plugins: `presence` permission (joins, parts, nick changes and user list), large own storage, `http` permission limited to the domains the administrator approves, a catalogue with one-click installation and a development mode with a live log.
- Official plugins: `!seen`, reminders, `!tell`, polls, channel stats and anti-flood.
- Web chat in the panel, a mentions view and read markers shared between devices (`draft/read-marker`).
- Several networks in a single connection for modern clients (`soju.im/bouncer-networks`).
- Notifications of mentions and private messages by Telegram, Discord, e-mail, your own web address and push notifications (the panel can be installed as an app).
- Automatic away message and nick; history retention per channel; history quotas per user.
- Backups from the panel: create, download, restore and automatic ones with rotation.
- Passkeys, sign-in with OpenID Connect and with LDAP.
- PostgreSQL as the database (`database.url`), active/standby high availability (`database.ha`) and `xbncd migrate-to-postgres`.
- ARM64 packages and Docker image; import of IPv6 servers; Grafana dashboard and Prometheus alerts.
- X: the wizard identifies with X when connecting (Login on Connect, mode +x).

## [0.7.0] - 2026-11-09

Testing and hardening before production, signed packages and updating from the panel. Still a test release; see `docs/STATUS.md`.

### Added

- DEB and RPM packages (`packaging/build-packages.sh`): they install the service and run `xbnc-setup` on the first installation; updating is installing the new package.
- Ed25519 release signing: `xbncd release keygen`, `sign` and `verify`, and `packaging/sign-packages.sh` (with optional GPG for apt/dnf repositories).
- Automatic publishing when a tag is created (`.github/workflows/release.yml`): signed packages, a GitHub release and the Docker image on `ghcr.io` with an SBOM.
- New version notices on Home and in *Settings* (`[updates] repository` or `url`), checked once a day.
- **Updating from the panel** with DEB/RPM packages and `[updates] public_key`: xBNC downloads and verifies the signed package, and the `xbnc-update` service (as `root`) verifies it again without trusting the xBNC process, refuses old versions and installs it. The result is shown in the panel and in the audit log.
- API: `GET /updates`, `POST /updates/check`, `POST /updates/install`.
- Continuous *fuzzing* (`fuzz/`, weekly in CI) of the IRC parser, DCC, the configuration importer, search, plugin manifests and running arbitrary plugins.
- Threat model (`docs/THREAT_MODEL.md`).
- Tests against real IRC servers (`tests/real_ircd.rs`): Ergo, InspIRCd, UnrealIRCd, Solanum and miniircd in CI.
- Load test (`cargo run --release --example loadtest`) and results in `docs/PERFORMANCE.md`.

### Security

- At most 16 unauthenticated IRC connections per IP address: a single machine can no longer take every slot of `max_connections`.
- Panel: at most 64 connections per IP and 4,096 in total, and connections without traffic for 2 minutes are closed (before, a single machine could exhaust the file descriptors by opening connections or sending requests byte by byte).
- The API no longer reveals which user identifiers exist to accounts not allowed to manage them.

### Fixed (found with *fuzzing*)

- The IRC parser refuses lines with CR, LF or NUL inside and commands that are not alphanumeric.
- DCC offers with control characters are refused.
- `xbncd plugin pack` with sections of impossible size returned an overflow instead of an error.
- A plugin with a long loop could exhaust the native stack and crash the process in builds where the compiler does not optimise the interpreter's calls: Wasmi now uses the loop execution mode, which never grows the stack.

### Fixed (found with the load tests)

- Memory: with many simultaneous logins, glibc kept the Argon2id blocks per thread (1.6 GB with 500 clients; now 55 MB).
- Argon2id is limited to one run per CPU at a time.
- History is stored by a writer thread that groups messages in one transaction: latency with 500 networks in a burst goes down from 70 ms to 21 ms and CPU to less than half.

### Fixed

- In English, Home, Users, Security and the examples of commands on connect showed some words in Spanish; `npm run i18n:check` now detects texts written outside `t()`.
- Imported history (new ids with old times) is ordered by time in search, pagination and playback.

## [0.6.0] - 2026-11-09

Plugins and DCC. Still a test release; see `docs/STATUS.md`.

### Added

- Third-party plugins in WebAssembly (`docs/PLUGINS.md`):
  - run with Wasmi: validated module, fuel (CPU) per event, 16 MB of memory, no access to files or the network (no WASI);
  - events (`load`, `connected`, `message`, `command`, `timer`) and declarative answers (`reply`, `tell`, `privmsg`, `notice`, `raw`) checked against the `send`, `raw` and `timer` permissions;
  - per-network settings validated with the manifest's schema, and persistent state;
  - they stop after five failures in a row and are not loaded if the file changes after installation;
  - **Plugins** page in the panel (install with a preview of the permissions, turn on on the server, uninstall) and a *Plugins* section in each network's Modules tab;
  - `*status modules/enable/disable/get/set` for plugins and `/msg *plugin` to talk to each one;
  - CLI: `xbncd plugin pack`, `check`, `install`, `remove` and `list`;
  - SDK for C (`sdk/c`, a header without libc, with the *dice* and *autoresponder* examples) and for Rust (`sdk/rust`, with the *stats* example).
- `dcc` module: sends (`DCC SEND`) and chats (`DCC CHAT`) through xBNC, in both directions, with passive offers and resume, a size limit and protection against connections to internal networks. Options `[dcc] public_ip` and `ports` in `xbnc.toml`.
- Metrics `xbnc_dcc_relays_total` and `xbnc_dcc_bytes_total`.
- API: `/plugins`, `/plugins/inspect`, `/plugins/{id}`, `/networks/{id}/plugins`. Schema migration 7. 140 tests.

### Fixed

- The language chosen on the sign-in page is saved to the account and is no longer overwritten by the previous language.
- Changing the default language in *Settings* applies at once to the panel (if the account uses the server's) and to open IRC connections.
- The IRC welcome (001-003) comes in the user's language.
- Changing the language or the modules no longer reconnects a network disconnected by hand.
- The audit log of changes in *Settings* does not show the webhook URL (it often carries a secret).

## [0.5.0] - 2026-11-09

Migration, search and monitoring. Still a test release; see `docs/STATUS.md`.

### Added

- Migration from another bouncer (`docs/DATA.md`):
  - it reads the block configuration file and, on the server, the data folder (SASL, NickServ, commands on connect, client certificates);
  - it creates users, networks, channels with their keys and the equivalent modules, with a preview and notices of what cannot be brought over;
  - salted SHA-256 passwords keep working and move to Argon2id on first sign-in; the others get a new password shown once;
  - panel: *Users > Import from another bouncer*; CLI: `xbncd import` (preview by default, `--apply`, `--logs`, `--utc-offset`).
- Import of text logs into the history (`xbncd import-logs`): messages, actions, notices and events; it can be repeated without duplicating.
- Full-text search in the history with SQLite FTS5: by words and prefixes, phrases in quotes, ignoring accents.
- API tokens (*Your account > API tokens*): read-only, read-write or metrics-only scope; expiry; last use and IP; revocation. The account's security actions still require a panel session.
- `GET /api/v1/metrics` in Prometheus format: networks by state, clients, traffic, messages, reconnections, logins, memory, database and active alerts.
- Configurable alerts in *Settings*: network without connection, failed logins, memory and database size. They are shown on Home, recorded in the audit log, sent over IRC to administrators and can be sent to a webhook compatible with Slack, Discord and Mattermost.
- Author credit (y2k) in the panel footer and in `xbncd --version`.
- API: `/tokens`, `/alerts`, `/metrics`, `/import/preview` and `/import/apply`. Schema migrations 5 and 6. 125 tests.

### Changed

- The automatic op challenge between bouncers uses HMAC-SHA256 and the `!XBNC-AUTOOP` tag.
- The documentation and the panel no longer refer to other products.

## [0.4.0] - 2026-11-08

Native modules and languages. Still a test release; see `docs/STATUS.md`.

### Added

- 13 modules configurable per network (`docs/MODULES.md`):
  - keep nick (keepnick);
  - automatic away with a summary on return (simple_away, autoaway, awaystore);
  - automatic op, halfop and voice by mask, with a key challenge (autoop);
  - rejoin after a kick (kickrejoin) and sticky channels (stickychan);
  - channel events in the history (buffextras), with `draft/event-playback` for modern clients;
  - log files in the classic IRC format, with retention (log);
  - replies to the device that asked (route_replies);
  - client certificate, generated or uploaded, with fingerprints and SASL EXTERNAL (cert);
  - aliases, watch words (watch), hide the MOTD (block_motd) and CTCP replies with flood protection (ctcpflood).
- The network's MOTD is stored and shown to clients when they connect and with `/motd`.
- Modules tab in each network and a Modules page with every module and a checkbox per network.
- Larger `*status`: `networks`, `modules`, `enable`, `disable`, `get`, `set`, `addline`, `dellines`, `setnick`, `language`, `clearhistory` and `seen`. New `*notes` and `*watch`.
- Notes per user (panel and `/msg *notes`) and last connection in Users.
- Complete panel in Spanish and English, with a selector on the sign-in page and in Your account; xBNC's IRC messages in each user's language; default language in `xbnc.toml` (`language`) and in Settings. `npm run i18n:check` in CI.
- Installer in Spanish or English depending on the system or with `--language`; it writes the default language.
- Redirection from `http://` to `https://` on the panel's TLS port.
- API: `/modules`, `/networks/{id}/modules`, `/networks/{id}/cert`, `/notes` and `/me/language`.
- Schema migration 4. 113 tests (14 new module tests against a simulated IRC server).

### Changed

- xBNC's CTCP replies (VERSION, PING, TIME) also work with no client connected.
- The panel's setup notice points to `sudo xbncd setup-code`.

## [0.3.0] - 2026-11-08

Installation without editing files and a better experience when connecting clients. Still a test release; see `docs/STATUS.md`.

### Added

- Automatic installer: by default it detects the machine's IP, generates a self-signed certificate valid for it, serves the panel at `https://IP:8443` with TLS, opens IRC on 6697 with SSL and on 6667 without SSL for the local network only, opens the ports in `ufw`/`firewalld` if they are active, waits for the service to start and shows the panel address and the setup code.
- Installer options: `--domain`, `--letsencrypt` (automatic certificate and renewal), `--ip`, `--behind-proxy`, `--web-port`, `--irc-port`, `--plain-port`, `--no-firewall`, `--reconfigure`.
- `lan_only` ports: they only accept clients from the local network (including Tailscale and local IPv6 addresses); the rest get a notice with the right port.
- Clear messages in the IRC client when using a TLS port without SSL, and TLS failures logged (certificate refused, TLS against a plain-text port).
- Commands on connect per network (like mIRC's *perform*), encrypted, written as in the client (`/msg`, `/mode`, `/quote`) with `$nick`. They are sent before joining the channels.
- Network wizard: login with X, Q and NickServ for networks without SASL.
- *Connect your IRC client* card with steps for HexChat, mIRC, WeeChat and irssi, a notice about self-signed certificates and the local port without SSL.
- Explanations in the panel for the usual connection errors.
- CLI: `xbncd info` (panel address and ports) and `xbncd setup-code`.
- Schema migration 3. 82 tests.

### Changed

- The setup code notice shows the real IP instead of `0.0.0.0`.
- After a “reconnecting too fast” notice from the network, xBNC waits at least 2 minutes before trying again.
- The example configuration serves the panel directly with TLS on 8443; the Nginx option is commented out.
- If the first administrator is created with the CLI, the panel stops asking for the code without restarting.

## [0.2.0] - 2026-11-08

Web panel, API and roles. Still a test release; see `docs/STATUS.md`.

### Added

- Web panel (React + TypeScript + Vite) built into the binary: live dashboard, network wizard with well-known networks, network management (connect, disconnect, reconnect, edit, delete), channels, connected devices, history with search across every conversation and TXT/JSON export, users, security, settings and account. Light and dark mode, responsive and keyboard navigable.
- Initial setup from the browser with a one-time code the service writes to its log.
- REST API `/api/v1` with an OpenAPI 3.1 specification and a WebSocket with statistics every 2 s.
- Five roles (superadministrator, administrator, moderator, user, limited user) with permissions and safeguards (nobody removes their own role; there is always a superadministrator).
- Network and device limits per user.
- History, limits and blocking settings editable live from the panel, stored in the database.
- Two-step verification (TOTP, RFC 6238) with a QR code for the panel.
- Panel sessions with an `HttpOnly`/`SameSite=Strict` cookie, CSRF, origin check, CSP and security headers, a per-IP request limit and brute-force blocking shared with IRC.
- Log of sign-in attempts (IRC and panel), IP unblocking and an audit log of every panel action.
- Metrics of memory, CPU, traffic, messages, reconnections and logins.
- Panel served with its own TLS or behind Nginx (`packaging/nginx/xbnc.conf`, `trust_proxy`).
- CLI: `xbncd user add --role`, `xbncd user role` and `xbncd user reset-2fa`.
- Schema migration 2 (applied automatically at start).
- 77 tests (8 new API tests against a real bouncer, and unit tests of roles, settings, TOTP, metrics, web and database).

### Changed

- Users created with `--admin` in v0.1.0 become superadministrators.
- The Docker image also builds the panel and exposes ports 8080/8443.

## [0.1.0] - 2026-11-08

First test release. Not fit for production; see `docs/STATUS.md`.

### Added

- Own IRC engine (`xbnc-proto`): parser and serialiser with IRCv3 tags, *casemapping*, ISUPPORT and CTCP.
- Connection to IRC networks with verified TLS 1.2/1.3, CAP 302, SASL PLAIN, alternative nick, reconnection with exponential *backoff* and *jitter*, *keepalive* and outgoing *flood* control.
- Multi-user, multi-network bouncer: channel state, topics and members; several simultaneous clients kept in sync.
- History in SQLite with per-device playback without duplicates and configurable retention.
- Capabilities for clients: `server-time`, `message-tags`, `echo-message`, `batch`, `sasl`, `draft/chathistory` (LATEST, BEFORE, AFTER, AROUND, BETWEEN, TARGETS).
- Login `user/network@device:password` and SASL PLAIN.
- `*status` commands: `help`, `status`, `channels`, `clients`, `jump`, `connect`, `disconnect`, `version`.
- Security: Argon2id, credential encryption with XChaCha20-Poly1305, per-IP brute-force blocking, credentials masked in logs, connection and queue limits.
- CLI: `init`, `check-config`, `user`, `network`, `channel`, `audit`, `backup`; reload with `SIGHUP`.
- systemd installer with *hardening*, Dockerfile, Docker Compose, test environment with Ergo and InspIRCd, uninstall, backup, restore and update scripts with *rollback*.
- 55 automatic tests and CI (rustfmt, clippy, MSRV 1.89, cargo-deny, shellcheck, Docker image).
