#!/bin/sh
# Smoke test scripts/install.sh in CLI-only mode against a local file:// release.
#
# The test builds a tiny fake release with a `cpc` shell script, runs the installer
# with CHIPACABRA_CLI_ONLY=1 into a temporary directory and checks the installed
# binary and the absence of desktop app artifacts.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/chipacabra-install-test.XXXXXX")"
cleanup() {
    rm -rf "$work"
}
trap cleanup EXIT HUP INT TERM

case "$(uname -s)" in
    Darwin)
        case "$(uname -m)" in
            arm64 | aarch64) target="aarch64-apple-darwin" ;;
            x86_64 | amd64) target="x86_64-apple-darwin" ;;
            *) echo "test-install-scripts: unsupported arch $(uname -m)" >&2; exit 1 ;;
        esac
        ;;
    Linux)
        case "$(uname -m)" in
            aarch64 | arm64) target="aarch64-unknown-linux-gnu" ;;
            x86_64 | amd64) target="x86_64-unknown-linux-gnu" ;;
            *) echo "test-install-scripts: unsupported arch $(uname -m)" >&2; exit 1 ;;
        esac
        ;;
    *) echo "test-install-scripts: unsupported OS $(uname -s)" >&2; exit 1 ;;
esac

release="${work}/release"
download="${release}/download/vtest"
stage="${work}/stage"
home="${work}/home"
bin="${work}/bin"
mkdir -p "$download" "$stage" "$home" "$bin"

cat > "${stage}/cpc" <<'EOF'
#!/bin/sh
if [ "${1:-}" = "--version" ]; then
    echo "cpc 0.0.0-test"
    exit 0
fi
echo "fake cpc"
EOF
chmod 755 "${stage}/cpc"

archive="cpc-${target}.tar.gz"
tar -czf "${download}/${archive}" -C "$stage" cpc
checksum="$(cd "$download" && { shasum -a 256 "$archive" 2>/dev/null || sha256sum "$archive"; } | awk '{ print $1 }')"
printf '%s  %s\n' "$checksum" "$archive" > "${download}/SHA256SUMS"

env -i \
    HOME="$home" \
    PATH="${bin}:/usr/bin:/bin:/usr/sbin:/sbin" \
    CHIPACABRA_BASE_URL="file://${release}" \
    CHIPACABRA_VERSION="test" \
    CHIPACABRA_INSTALL_DIR="${bin}" \
    CHIPACABRA_CLI_ONLY=1 \
    CHIPACABRA_NO_LAUNCH=1 \
    sh "${root}/scripts/install.sh" > "${work}/install.log" 2>&1

[ -x "${bin}/cpc" ] || { echo "test-install-scripts: cpc was not installed" >&2; cat "${work}/install.log" >&2; exit 1; }
[ "$("${bin}/cpc" --version)" = "cpc 0.0.0-test" ] || { echo "test-install-scripts: installed cpc is not runnable" >&2; exit 1; }
if [ -e "${bin}/chipacabra-gui" ] || [ -e "${home}/Applications/chipacabra.app" ] || [ -e "${home}/Applications/Chipacabra.app" ]; then
    echo "test-install-scripts: CLI-only mode installed desktop artifacts" >&2
    exit 1
fi
grep -Fq "Installed cpc 0.0.0-test to ${bin}/cpc" "${work}/install.log" || {
    echo "test-install-scripts: unexpected installer output" >&2
    cat "${work}/install.log" >&2
    exit 1
}

# CHIPACABRA_CLI_ONLY=1 with CHIPACABRA_LAUNCH=gui must be rejected.
if env -i HOME="$home" PATH="${bin}:/usr/bin:/bin" CHIPACABRA_CLI_ONLY=1 CHIPACABRA_LAUNCH=gui \
    sh "${root}/scripts/install.sh" > "${work}/reject.log" 2>&1; then
    echo "test-install-scripts: CLI-only mode accepted CHIPACABRA_LAUNCH=gui" >&2
    exit 1
fi
grep -Fq "cannot be used with CHIPACABRA_CLI_ONLY=1" "${work}/reject.log" || {
    echo "test-install-scripts: missing launch rejection message" >&2
    cat "${work}/reject.log" >&2
    exit 1
}

echo "test-install-scripts: install.sh CLI-only smoke test passed"
