#!/usr/bin/env bash
# Security check for the xBNC sources, for developers and the weekly CI job.
#
#   ./scripts/security-check.sh            run every check that is installed
#   ./scripts/security-check.sh --strict   a missing tool counts as a failure
#   ./scripts/security-check.sh --fuzz N   also fuzz each target for N seconds
#
# Tools (each one is skipped with a notice if it is not installed):
#   cargo audit, cargo deny, cargo clippy, cargo geiger, cargo fuzz (nightly),
#   npm audit, shellcheck, gitleaks
#
# At the end it prints a summary by severity. Exit code: 0 when there is
# nothing high or critical, 1 otherwise.
set -u -o pipefail

cd "$(dirname "$0")/.." || exit 1

STRICT=0
FUZZ_SECONDS=0
while [ $# -gt 0 ]; do
    case "$1" in
        --strict) STRICT=1 ;;
        --fuzz) FUZZ_SECONDS="${2:-60}"; shift ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) echo "Unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

LOG_DIR="$(mktemp -d)"
trap 'rm -rf "$LOG_DIR"' EXIT

CRITICAL=0
HIGH=0
MEDIUM=0
LOW=0
SKIPPED=()
RESULTS=()

have() { command -v "$1" >/dev/null 2>&1; }
cargo_has() { cargo "$1" --version >/dev/null 2>&1; }

# record NAME SEVERITY STATUS  (STATUS: ok | fail | skip)
record() {
    local name="$1" sev="$2" status="$3"
    case "$status" in
        ok) RESULTS+=("  ok      $name") ;;
        skip)
            SKIPPED+=("$name")
            RESULTS+=("  skipped $name (not installed)")
            if [ "$STRICT" = 1 ]; then HIGH=$((HIGH + 1)); fi
            ;;
        fail)
            RESULTS+=("  $sev $name (see the output above)")
            case "$sev" in
                CRITICAL) CRITICAL=$((CRITICAL + 1)) ;;
                HIGH) HIGH=$((HIGH + 1)) ;;
                MEDIUM) MEDIUM=$((MEDIUM + 1)) ;;
                *) LOW=$((LOW + 1)) ;;
            esac
            ;;
    esac
}

section() { printf '\n== %s ==\n' "$1"; }

# Runs a command, shows its output and records the result.
check() {
    local name="$1" sev="$2"
    shift 2
    section "$name"
    if "$@" 2>&1 | tee "$LOG_DIR/out"; then
        record "$name" "$sev" ok
    else
        record "$name" "$sev" fail
    fi
}

# 1. Known vulnerabilities in Rust dependencies.
if cargo_has audit; then
    check "cargo audit (Rust advisories)" CRITICAL cargo audit --deny warnings
else
    record "cargo audit" HIGH skip
fi

# 2. Licenses, banned crates, sources and advisories (deny.toml).
if cargo_has deny; then
    check "cargo deny (licenses, bans, sources)" HIGH cargo deny check licenses bans sources advisories
else
    record "cargo deny" HIGH skip
fi

# 3. Strict lints.
if cargo_has clippy; then
    check "cargo clippy (strict)" MEDIUM cargo clippy --workspace --all-targets --locked -- \
        -D warnings -D clippy::dbg_macro -D clippy::todo -D clippy::unimplemented \
        -D clippy::undocumented_unsafe_blocks
else
    record "cargo clippy" MEDIUM skip
fi

# 4. Unsafe code in the dependency tree (information only).
if cargo_has geiger; then
    section "cargo geiger (unsafe code, information)"
    if (cd crates/xbncd && cargo geiger --output-format Ratio 2>&1 | tail -n 40); then
        record "cargo geiger" LOW ok
    else
        record "cargo geiger" LOW fail
    fi
else
    record "cargo geiger" LOW skip
fi

# 5. Fuzzing (optional, needs nightly and cargo-fuzz).
if [ "$FUZZ_SECONDS" -gt 0 ]; then
    if cargo +nightly fuzz --version >/dev/null 2>&1; then
        for t in fuzz/fuzz_targets/*.rs; do
            target="$(basename "$t" .rs)"
            check "cargo fuzz $target (${FUZZ_SECONDS}s)" HIGH \
                sh -c "cd fuzz && cargo +nightly fuzz run '$target' -- -max_total_time=$FUZZ_SECONDS -rss_limit_mb=2048"
        done
    else
        record "cargo fuzz" HIGH skip
    fi
fi

# 6. Panel dependencies: only high and critical advisories fail.
if have npm; then
    section "npm audit (panel)"
    (cd web && npm audit --omit=dev --json >"$LOG_DIR/npm.json" 2>/dev/null)
    if have node && [ -s "$LOG_DIR/npm.json" ]; then
        read -r n_crit n_high n_mod n_low < <(node -e '
            const v = (JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).metadata || {}).vulnerabilities || {};
            console.log(v.critical || 0, v.high || 0, v.moderate || 0, v.low || 0);
        ' "$LOG_DIR/npm.json")
        echo "critical: $n_crit  high: $n_high  moderate: $n_mod  low: $n_low"
        CRITICAL=$((CRITICAL + n_crit))
        HIGH=$((HIGH + n_high))
        MEDIUM=$((MEDIUM + n_mod))
        LOW=$((LOW + n_low))
        RESULTS+=("  done    npm audit ($n_crit critical, $n_high high, $n_mod moderate, $n_low low)")
    else
        record "npm audit" HIGH fail
    fi
else
    record "npm audit" HIGH skip
fi

# 7. Shell scripts.
if have shellcheck; then
    check "shellcheck (scripts)" MEDIUM shellcheck scripts/*.sh testenv/setup.sh docker/entrypoint.sh
else
    record "shellcheck" MEDIUM skip
fi

# 8. Secrets committed by mistake.
if have gitleaks; then
    if [ -d .git ]; then
        check "gitleaks (secrets in the history)" CRITICAL gitleaks detect --no-banner --redact
    else
        check "gitleaks (secrets in the files)" CRITICAL gitleaks detect --no-banner --redact --no-git
    fi
else
    record "gitleaks" CRITICAL skip
fi

section "Summary"
printf '%s\n' "${RESULTS[@]}"
echo
echo "  critical: $CRITICAL  high: $HIGH  medium: $MEDIUM  low: $LOW"
if [ "${#SKIPPED[@]}" -gt 0 ]; then
    echo "  not installed: ${SKIPPED[*]}"
fi
if [ $((CRITICAL + HIGH)) -gt 0 ]; then
    echo "  Result: FAIL (fix the critical and high findings before a release)"
    exit 1
fi
echo "  Result: OK"
