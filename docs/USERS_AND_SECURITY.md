<a id="security"></a>

# Users, roles and security

*Part of the xBNC 1.1.10 documentation. The same content, with search, is published as the xBNC wiki, a website of its own. These files are generated from the wiki; to change them, change the wiki.*

### Roles

| Role | Who it is for |
| --- | --- |
| `superadmin` | Everything, including system settings, plugins, backups, updates, import and managing other administrators. |
| `admin` | Manages users (except administrators and superadministrators), every network and security; sees the system. |
| `moderator` | Sees users and the audit log, and can suspend and reactivate normal and limited users. |
| `user` | Manages their own networks, channels and history. It is the default role. |
| `limited` | Uses networks an administrator prepares for them; manages channels and history, but does not add, edit or delete networks. |

### What each role can do

| Permission | superadmin | admin | moderator | user | limited |
| --- | --- | --- | --- | --- | --- |
| Edit system settings, install plugins, backups, import, update | yes | — | — | — | — |
| See the system, manage users, security and every network | yes | yes | — | — | — |
| See users and the audit log, suspend users | yes | yes | yes | — | — |
| Manage their own networks | yes | yes | yes | yes | — |
| Use their networks, channels, history, chat, modules and plugins | yes | yes | yes | yes | yes |

An administrator only manages roles below their own; nobody can change their own role or promote themselves, and there is always at least one superadministrator. Users do not see other people's networks (the API answers 404).

### Accounts

- User names: 1 to 32 characters `A-Z a-z 0-9 . _ -`, not case-sensitive. Passwords: at least 10 characters.
- Per-user quotas: networks (`max_networks`), devices (`max_clients`) and history space in MB (`max_history_mb`). Empty: the server's general value.
- Suspending an account closes its access and disconnects its networks. Deleting it also removes its networks and history.
- Changing or resetting the password closes the account's other panel sessions.
- **Recovery e-mail**: each user can add one in *Your account* (changing it asks for the password), and administrators can set it when creating or editing a user and send an **invitation** (a link valid 48 hours to choose their own password). With a mail server and `public_url`, the sign-in page offers “Forgot your password?”: a link valid 30 minutes that works once, the answer is the same whether the account exists or not, and every session is closed after the change. Accounts whose password lives in LDAP are not reset here.

### Ways to sign in to the panel

- **User and password**, with optional **two-step verification** (TOTP, RFC 6238, with a QR code) using Google Authenticator, Aegis, 1Password or another compatible app. The secret is stored encrypted; a wrong code counts as a failed attempt and each code works only once. IRC clients still sign in with the password only, because the protocol has no second step; that is why, on an account with two-step verification, the administration commands of `*status` over IRC need a sign-in with a client certificate (CertFP or SASL EXTERNAL). With a password alone they answer that the panel must be used.
- **Passkeys** (WebAuthn): sign in with the device's fingerprint, face or PIN. They are added and removed in *Your account*.
- **OpenID Connect** (Google, Microsoft, Keycloak, Authentik…) and **LDAP**, if the administrator configures them in `xbnc.toml` (see [Configuration](CONFIGURATION.md#configuration)). An external account is linked and unlinked in *Your account*. The provider's e-mail is only used when the provider marks it as verified, and a new external sign-in is linked on its own to an existing account only when `link_existing = true`, the user name matches exactly (not one taken from the e-mail) and the account is a normal or limited user: moderators and administrators link their external account themselves from *Your account*. Signing in through the provider does not ask for xBNC's own two-step code: the second step is the provider's, so require it there for accounts with two-step verification.

### Security measures

| Area | Measure |
| --- | --- |
| Passwords | Argon2id (m = 19 MiB, t = 2, p = 1). A user that does not exist costs the same to check, so as not to reveal which accounts exist. At most one computation per CPU at a time, so a flood of attempts cannot exhaust the memory. |
| Stored credentials | SASL and server passwords, channel keys, commands on connect, services passwords, FiSH keys, TOTP secrets and certificate keys, encrypted with XChaCha20-Poly1305. The key lives outside the database (secret.key, permissions 0600 checked at start). |
| TLS | rustls, TLS 1.2 and 1.3 only. Towards the networks the certificate is verified with the system store, with no option to turn it off. A trusted certificate (addfingerprint) accepts only that exact SHA-256 fingerprint, and the signatures of the TLS handshake are still checked. |
| Plain text | Forbidden on public addresses unless insecure = true is set explicitly. The default port without TLS only accepts the local network. |
| Brute force | IP blocked after 5 failures in 10 minutes for 15 minutes (configurable), shared between IRC (PASS and SASL), the panel and API tokens. IPv6 addresses count by their /64 block, so changing address inside it does not start again. Each account also has its own limit (10 times the IP one): attempts from many addresses against one account stop too. That block only applies to addresses that have not signed in to the account in the last 30 days, so nobody can lock its owner out by failing on purpose: the owner's devices and client certificates keep working, and the refused attempts do not count against the address. Wrong two-step codes count for the IP and the account, and also have a limit of their own per account (twice the IP one: 10 by default) that applies from every address, known or not; after it the code step is closed for that account until the block ends, and the panel tells its owner that someone may know the password. On an account with two-step verification, a password login over IRC (where there is no second step) does not clear the address's failures; a client certificate does. People who share the owner's IP (same /64, the same NAT or carrier-grade NAT) count as the owner's devices for the account block: only the IP limit stops them. At most 16 unauthenticated IRC connections per IP. |
| Internal addresses | A network, a backup server or a certificate check pointing to this machine or its local network (127.0.0.0/8, 10.0.0.0/8, 192.168.0.0/16, fe80::/10, fc00::/7…) is only accepted for administrators (over IRC, an administrator with two-step verification also needs a client certificate), so the bouncer cannot be used to reach internal services. Addresses that carry an IPv4 address inside (NAT64, 6to4, Teredo, `::a.b.c.d`) are checked by that address. It is checked when saving (panel, API and `*status`) and again when connecting, after resolving the name. `[limits] private_networks = true` allows it for everyone, for example with an IRC server on the same machine. |
| DNS blocklists (DNSBL) | Optional, in *Security → Blocklists (DNSBL)*: sign-ins from addresses listed in DroneBL or the lists you choose are refused, on the panel (password, passkey, OpenID Connect, tokens, reset links) and on IRC. Exceptions by CIDR, answers cached (60 minutes by default) and a button to check an address. If a list does not answer within 3 seconds, the sign-in goes ahead. |
| IRC client certificates | An IRC client can sign in with a TLS certificate whose SHA-256 fingerprint is in *Your account → IRC client certificates* (adding one asks for the password), with SASL EXTERNAL or without a password. Only on IRC TLS ports of their own, never on the port shared with the panel. |
| SASL towards the networks | SCRAM-SHA-256 when the network offers it (the password never travels, and the server's proof is checked), PLAIN over TLS otherwise, and EXTERNAL with a client certificate. |
| Sign-in notices | Users can be told about sign-ins from new addresses, and administrators too, over IRC and the alert webhook. |
| Logs | Passwords, AUTHENTICATE, OPER and messages to services (NickServ IDENTIFY, X LOGIN, Q AUTH…) are never logged, at any level, nor in the raw capture of a network; neither are commands such as IDENTIFY, LOGIN, REGISTER or VERIFY sent on their own or through the short names of services (NS, CS…). |
| Input | Lines limited to 8703 bytes; any CR or LF inside a line cuts it, to prevent command injection; nicks, names and texts of modules and plugins validated. |
| Resources | Limits on total connections and on clients and networks per user; bounded queues per client and towards the server; maximum registration time. |
| SQL | Every query uses bound parameters. |
| Privileges | The service runs as the unprivileged xbnc user, with systemd isolation. In Docker: unprivileged user, read-only, no capabilities. |
| Panel: sessions | A random 256-bit token in an HttpOnly, SameSite=Strict and Secure cookie; the database only holds its SHA-256. Sliding expiry (12 h by default). |
| Panel: CSRF and origin | CSRF token required on every request that changes something; requests and WebSockets with another site's Origin are refused. |
| Panel: headers | Strict CSP without external or inline scripts, X-Frame-Options: DENY, nosniff, Referrer-Policy: no-referrer, HSTS with TLS and Cache-Control: no-store on the API. |
| Panel: abuse | 20 requests per second per IP, bodies up to 256 KB (4 MB for plugins), 64 connections per IP and 4,096 in total, closing after 2 minutes without traffic and 10 s for the TLS handshake. With trust\_proxy the real IP behind Nginx is used. |
| First access | The first account can only be created with a one-time code that the service writes to its log and to a private file (0600) in its data folder, which sudo xbncd setup-code shows. |
| Secrets in the API | Passwords are never returned; only whether they exist. |
| API tokens | 256 bits with the xbnc\_ prefix; only their SHA-256 is stored. Scope, expiry, last use and IP visible, immediate revocation. |
| Modules | Built into the program: no external code is loaded. Auto op: \*!\*@\* is refused; with a key, a random challenge answered with HMAC-SHA256 and compared in constant time. |
| Log files | Paths built only from sanitised names (a channel cannot leave its folder), folders 0700 and files 0600. |
| Plugins | WebAssembly in the Wasmi interpreter, with fuel (CPU) per event, 16 MB of memory, no access to files or a network of their own. Actions checked against the permissions. Only a superadministrator installs, seeing the SHA-256 fingerprint; a file that changes after installation is not loaded. Five failures in a row stop it. |
| DCC | Offers from IRC cannot make xBNC connect to internal networks or to ports below 1024 (unless allowed). For your own sends it only connects back to your device's IP. Each port accepts a single connection, with a timeout, a size limit and closing when idle. |
| Services login | On networks without NickServ automatic mode never sends the password. |
| Translations | Language files are data, not code: an IRC text with line breaks or control characters, or with placeholders different from the English ones, is ignored. Files of 2 MB at most and 100 languages. |
| FiSH | Key exchange accepts 5 requests per minute and 100 keys per session; decrypted text cannot break lines. |
| Webhooks | http(s) only, no user in the URL or control characters, certificate verified, no redirects followed, 10 s at most. |
| Import | Superadministrators only; it never grants that role; the preview returns no secrets. |
| Audit log | Every action of the panel, of IRC and of the command line is recorded with date, author and detail (Security → Audit, or xbncd audit). |
| Fuzzing | IRC parser, DCC, importer, search, manifests and plugin execution, every week in CI with earlier failures as regressions. |

<a id="dnsbl"></a>

### Blocklists (RBL / DNSBL)

A DNS blocklist (also called RBL or DNSBL) is a public list of addresses known for attacks, bots, open proxies or spam. With it turned on, xBNC refuses sign-ins from the addresses on the lists you choose, before checking any password: in the panel (password, passkey, OpenID Connect, API tokens and reset links) and on IRC. It is off by default.

1. In the panel, *Security → Blocklists (DNSBL)* (administrators), turn it on.
2. Choose the lists: DroneBL (`dnsbl.dronebl.org`) comes ready, and you can add up to 20, one zone per line. A list that answers with several codes can be limited to some of them: `rbl.example.org=127.0.0.3,127.0.0.5` blocks only those answers.
3. Add the exceptions, addresses or networks that are never checked (up to 500): `203.0.113.7`, `198.51.100.0/24`, `2001:db8::/32`. Local and private addresses are never checked.
4. Save. The **Check an address** button says whether an address is listed, and in which list.

Each answer is remembered for 60 minutes (from 1 to 1,440), so the lists are not asked again on every sign-in. If a list does not answer within 3 seconds, the sign-in goes ahead: a broken list never locks your users out. Refused sign-ins appear in *Security → Login attempts*, with the reason “DNS blocklist”.

<a id="password-attacks"></a>

### Protection against password attacks

It is always on and needs nothing: xBNC counts the failed sign-ins and blocks whoever keeps trying.

- **By address:** 5 failures in 10 minutes block the address for 15 minutes, on IRC (PASS and SASL), in the panel and with API tokens at the same time. IPv6 addresses count by their /64 block, so changing address inside it does not start again. The numbers are changed in *Settings → Login protection*.
- **By account:** many failures against one account from many addresses also stop, but only for addresses that have not signed in to that account in the last 30 days: nobody can lock the owner out by failing on purpose.
- **Two-step codes:** wrong codes have their own limit per account; after it the code step closes until the block ends, and the panel tells the owner that someone may know the password.
- **Connections:** at most 16 IRC connections without signing in per address.

Every detail is in the table above (Brute force row), and the blocked addresses are listed in *Security → Blocked IPs*, where they can be unblocked.

### Recommendations

- Use a real certificate (Let's Encrypt) and do not publish plain-text ports.
- Keep backups encrypted: they contain the secret key.
- Every connection to the networks leaves from the server's IP: if a user misbehaves on a network, the server's IP may end up banned.
- Turn on two-step verification or a passkey on administration accounts.

To report a vulnerability, follow `SECURITY.md`: do not publish it; use the repository's private advisory. Answer within 3 days at most, assessment within 7 and a fix within 90 at most. The complete threat model is in [Threat model](THREAT_MODEL.md#threat-model).
