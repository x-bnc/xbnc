# shellcheck shell=bash
# Installs the helper that lets the panel install a new version by itself
# (Settings → Updates → "Update now"). Sourced by install.sh and update.sh,
# which set SRC_DIR. Only for installations made with these scripts: the
# DEB and RPM packages bring the same two units.
#
# xbnc-update.path watches /var/lib/xbnc/updates/pending.json, which xBNC
# writes after downloading a release .zip and checking its signature, and
# starts xbnc-update.service. That service runs `xbncd apply-update` as
# root: it checks the signature again with the release key, refuses older
# versions and runs the scripts/update.sh of that .zip (backup, new binary,
# restart, and back to the previous version if it does not start).

xbnc_install_update_helper() {
    [[ -d /run/systemd/system ]] || return 0
    local unit=/etc/systemd/system/xbnc-update.service
    sed 's#/usr/bin/xbncd#/usr/local/bin/xbncd#g' "$SRC_DIR/packaging/systemd/xbnc-update.service" > "$unit.new"
    chmod 0644 "$unit.new"
    mv "$unit.new" "$unit"
    install -m 0644 "$SRC_DIR/packaging/systemd/xbnc-update.path" /etc/systemd/system/xbnc-update.path
    systemctl daemon-reload
    systemctl enable --now xbnc-update.path >/dev/null 2>&1 || return 1
}
