#!/usr/bin/env bash
# Writes the notes of a GitHub release: the version's section of
# CHANGELOG.md, then how to install, update and check the download, and the
# same in Spanish (CHANGELOG.es.md) after the line `<!-- xbnc:es -->`. The
# panel (Settings → Updates) shows the part in the user's language and
# leaves out the install, update and checking sections, since it gives its
# own update command.
#
#   packaging/release-notes.sh 1.1.8 > notes.md
#
# Used by .github/workflows/release.yml; it can be run by hand to see the notes.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
V="${1:?usage: $0 VERSION}"
V="${V#v}"
[[ "$V" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a version: $V" >&2; exit 2; }

section() { # section FILE: the body of "## [V]" up to the next "## "
    awk -v v="$V" '
        index($0, "## [" v "]") == 1 || index($0, "## " v " ") == 1 { f = 1; next }
        /^## / && f { exit }
        f' "$1" | sed -e '/./,$!d' | sed -e ':a' -e '/^\n*$/{$d;N;ba' -e '}'
}

EN="$(section "$ROOT/CHANGELOG.md")"
ES="$(section "$ROOT/CHANGELOG.es.md")"
[[ -n "$EN" ]] || { echo "CHANGELOG.md has no section for $V" >&2; exit 1; }
[[ -n "$ES" ]] || { echo "CHANGELOG.es.md has no section for $V" >&2; exit 1; }

cat <<EOF
$EN

---

**Installation**

\`\`\`bash
unzip xbnc-$V.zip && cd xbnc
sudo ./scripts/install.sh
\`\`\`

Nothing has to be installed first. On 64-bit PCs and servers (x86_64) and on ARM (aarch64), with glibc 2.28 or later (any distribution from 2019 on), the .zip brings the ready-made program in \`bin/\`, built by GitHub from the tag, and the installer uses it after checking it against \`bin/SHA256SUMS\`: nothing is built. On other machines, or with \`--build\`, it installs what is needed and builds it. The guide: [Installation](https://xbnc.org/wiki/#install).

**Updating from an earlier version**

Your configuration, users, networks and history are kept. On the server:

\`\`\`bash
unzip -o xbnc-$V.zip && cd xbnc
sudo ./scripts/update.sh
\`\`\`

It can be unpacked over the folder of the earlier version (\`-o\` replaces its files without asking). \`update.sh\` makes a backup, installs the ready-made program of \`bin/\` (on x86_64 and ARM nothing is built), restarts xBNC and goes back to the previous version (and its database) if the new one does not start. From 1.1.8 on, installations made with \`install.sh\` can also update from the panel: *Settings → Updates → Update now*. With a DEB or RPM package, install the new package with \`apt\` or \`dnf\`.

**Checking the download**

\`\`\`bash
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify xbnc-$V.zip --repo x-bnc/xbnc
\`\`\`

The .zip and the programs are built by GitHub from the tag \`v$V\`; the attestation proves it.

<!-- xbnc:es -->

## Español

$ES

---

**Instalación**

\`\`\`bash
unzip xbnc-$V.zip && cd xbnc
sudo ./scripts/install.sh
\`\`\`

No hay que instalar nada antes. En PC y servidores de 64 bits (x86_64) y en ARM (aarch64), con glibc 2.28 o posterior (cualquier distribución desde 2019), el .zip trae en \`bin/\` el programa ya compilado por GitHub a partir de la etiqueta, y el instalador lo usa después de comprobarlo con \`bin/SHA256SUMS\`: no se compila nada. En otras máquinas, o con \`--build\`, instala lo necesario y lo compila. La guía: [Instalación](https://xbnc.org/wiki/es/#install).

**Actualizar desde una versión anterior**

Se conservan tu configuración, usuarios, redes e historial. En el servidor:

\`\`\`bash
unzip -o xbnc-$V.zip && cd xbnc
sudo ./scripts/update.sh
\`\`\`

Se puede descomprimir encima de la carpeta de la versión anterior (\`-o\` sustituye sus ficheros sin preguntar). \`update.sh\` hace una copia de seguridad, instala el programa ya compilado de \`bin/\` (en x86_64 y ARM no se compila nada), reinicia xBNC y vuelve a la versión anterior (y a su base de datos) si la nueva no arranca. Desde la 1.1.8, las instalaciones hechas con \`install.sh\` también se pueden actualizar desde el panel: *Ajustes → Actualizaciones → Actualizar ahora*. Con un paquete DEB o RPM, instala el paquete nuevo con \`apt\` o \`dnf\`.

**Comprobar la descarga**

\`\`\`bash
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify xbnc-$V.zip --repo x-bnc/xbnc
\`\`\`

GitHub construye el .zip y los programas a partir de la etiqueta \`v$V\`; la atestación lo demuestra.
EOF
