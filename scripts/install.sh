#!/bin/sh
# Install the Chipacabra desktop app and the `cpc` CLI on macOS or Linux.
#
# Usage:
#   curl -fsSL https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.sh | sh
#
# Environment overrides:
#   CHIPACABRA_VERSION      Release tag with or without the leading "v" (default: latest)
#   CHIPACABRA_INSTALL_DIR  CLI destination directory (default: $HOME/.local/bin)
#   CHIPACABRA_APP_DIR      App destination directory (default: /Applications; the script
#                           asks for administrator rights when it is not writable)
#   CHIPACABRA_BASE_URL     Releases base URL (used for testing)
#   CHIPACABRA_CLI_ONLY     Set to 1 to install only cpc (skip the desktop app)
#   CHIPACABRA_LAUNCH       What to start: gui, tui or none (skips the prompt)
#   CHIPACABRA_NO_LAUNCH    Set to 1 to skip the prompt and start nothing
set -eu

repo="Xopoiii/Chipacabra"
base_url="${CHIPACABRA_BASE_URL:-https://github.com/${repo}/releases}"
if [ -n "${CHIPACABRA_VERSION:-}" ]; then
    tag="v${CHIPACABRA_VERSION#v}"
    download_url="${base_url}/download/${tag}"
else
    download_url="${base_url}/latest/download"
fi
install_dir="${CHIPACABRA_INSTALL_DIR:-${HOME}/.local/bin}"
app_dir="${CHIPACABRA_APP_DIR:-/Applications}"
if [ "$app_dir" != "/" ]; then
    app_dir="${app_dir%/}"
fi
cli_only=0
if [ "${CHIPACABRA_CLI_ONLY:-}" = "1" ]; then
    cli_only=1
fi
launch="${CHIPACABRA_LAUNCH:-}"
if [ "${CHIPACABRA_NO_LAUNCH:-}" = "1" ]; then
    launch="none"
fi
case "$launch" in
    "" | gui | tui | none) ;;
    *) printf 'install.sh: invalid CHIPACABRA_LAUNCH value: %s (use gui, tui or none)\n' "$launch" >&2; exit 1 ;;
esac
if [ "$cli_only" -eq 1 ] && [ "$launch" = "gui" ]; then
    printf 'install.sh: CHIPACABRA_LAUNCH=gui cannot be used with CHIPACABRA_CLI_ONLY=1\n' >&2
    exit 1
fi

fail() {
    printf 'install.sh: %s\n' "$1" >&2
    exit 1
}

case "$(uname -s)" in
    Darwin)
        os="macos"
        case "$(uname -m)" in
            arm64 | aarch64) target="aarch64-apple-darwin" ;;
            x86_64 | amd64) target="x86_64-apple-darwin" ;;
            *) fail "unsupported architecture: $(uname -m)" ;;
        esac
        ;;
    Linux)
        os="linux"
        case "$(uname -m)" in
            aarch64 | arm64) target="aarch64-unknown-linux-gnu" ;;
            x86_64 | amd64) target="x86_64-unknown-linux-gnu" ;;
            *) fail "unsupported architecture: $(uname -m)" ;;
        esac
        ;;
    *) fail "unsupported operating system: $(uname -s) (this script supports macOS and Linux; use install.ps1 on Windows)" ;;
esac

cli_archive="cpc-${target}.tar.gz"
gui_archive="chipacabra-gui-${target}.tar.gz"
tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/chipacabra.XXXXXX")
cleanup() {
    rm -rf "$tmp_dir"
}
trap cleanup EXIT HUP INT TERM

if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -qO "$2" "$1"; }
else
    fail "curl or wget is required"
fi

checksum_for() {
    awk -v file="$1" '{ name = $2; sub(/^\*/, "", name) } name == file { print $1; exit }' "${tmp_dir}/SHA256SUMS"
}

sha256_of() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{ print $1 }'
    elif command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{ print $1 }'
    else
        fail "shasum or sha256sum is required to verify the download"
    fi
}

verify_archive() {
    archive="$1"
    expected=$(checksum_for "$archive")
    [ -n "$expected" ] || fail "no checksum for ${archive} in SHA256SUMS"
    actual=$(sha256_of "${tmp_dir}/${archive}")
    [ "$actual" = "$expected" ] || fail "SHA-256 checksum mismatch for ${archive}"
}

if [ "$cli_only" -eq 1 ]; then
    printf 'Downloading %s and SHA256SUMS...\n' "$cli_archive"
    fetch "${download_url}/${cli_archive}" "${tmp_dir}/${cli_archive}"
    fetch "${download_url}/SHA256SUMS" "${tmp_dir}/SHA256SUMS"
    verify_archive "$cli_archive"
    tar -xzf "${tmp_dir}/${cli_archive}" -C "${tmp_dir}"
else
    printf 'Downloading %s, %s and SHA256SUMS...\n' "$gui_archive" "$cli_archive"
    fetch "${download_url}/${gui_archive}" "${tmp_dir}/${gui_archive}"
    fetch "${download_url}/${cli_archive}" "${tmp_dir}/${cli_archive}"
    fetch "${download_url}/SHA256SUMS" "${tmp_dir}/SHA256SUMS"

    verify_archive "$gui_archive"
    verify_archive "$cli_archive"

    mkdir -p "${tmp_dir}/gui"
    tar -xzf "${tmp_dir}/${gui_archive}" -C "${tmp_dir}/gui"
    tar -xzf "${tmp_dir}/${cli_archive}" -C "${tmp_dir}"
fi
[ -f "${tmp_dir}/cpc" ] || fail "${cli_archive} does not contain cpc"
if [ "$cli_only" -eq 0 ]; then
    if [ "$os" = "macos" ]; then
        [ -d "${tmp_dir}/gui/Chipacabra.app" ] || fail "${gui_archive} does not contain Chipacabra.app"
        [ -x "${tmp_dir}/gui/Chipacabra.app/Contents/MacOS/chipacabra-gui" ] \
            || fail "${gui_archive} does not contain a runnable Chipacabra.app"
    else
        [ -x "${tmp_dir}/gui/chipacabra-gui" ] \
            || fail "${gui_archive} does not contain a runnable chipacabra-gui"
    fi
fi

mkdir -p "$install_dir"
install -m 755 "${tmp_dir}/cpc" "${install_dir}/cpc"

cpc_version=$("${install_dir}/cpc" --version)
printf 'Installed %s to %s\n' "$cpc_version" "${install_dir}/cpc"

app_dest=""
if [ "$cli_only" -eq 0 ]; then
    if [ "$os" = "macos" ]; then
        app_dest="${app_dir}/Chipacabra.app"
        legacy_dest="${app_dir}/chipacabra.app"
        install_macos_app() {
            if [ "$(id -u)" -eq 0 ] || { [ -d "$app_dir" ] && [ -w "$app_dir" ]; }; then
                mkdir -p "$app_dir"
                rm -rf "$app_dest" "$legacy_dest"
                cp -R "${tmp_dir}/gui/Chipacabra.app" "$app_dest"
                xattr -dr com.apple.quarantine "$app_dest" >/dev/null 2>&1 || :
            else
                command -v osascript >/dev/null 2>&1 \
                    || fail "cannot write to ${app_dir}; run with administrator rights or set CHIPACABRA_APP_DIR"
                printf 'Administrator permission is required to install Chipacabra into %s...\n' "$app_dir"
                osascript - "${tmp_dir}/gui/Chipacabra.app" "$app_dest" "$legacy_dest" "$app_dir" <<'APPLESCRIPT'
on run argv
    set srcPath to item 1 of argv
    set destPath to item 2 of argv
    set legacyPath to item 3 of argv
    set appDir to item 4 of argv
    set commandText to "/bin/mkdir -p " & quoted form of appDir & " && /bin/rm -rf " & quoted form of destPath & " " & quoted form of legacyPath & " && /bin/cp -R " & quoted form of srcPath & " " & quoted form of destPath & " && (/usr/bin/xattr -dr com.apple.quarantine " & quoted form of destPath & " 2>/dev/null || true)"
    do shell script commandText with administrator privileges
end run
APPLESCRIPT
            fi
            lsregister="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
            if [ -x "$lsregister" ]; then
                "$lsregister" -f "$app_dest" >/dev/null 2>&1 || :
            fi
            touch "$app_dest" 2>/dev/null || :
        }
        install_macos_app
        # Remove a legacy lowercase copy in the per-user Applications folder too.
        if [ "$app_dest" != "${HOME}/Applications/Chipacabra.app" ]; then
            rm -rf "${HOME}/Applications/chipacabra.app" >/dev/null 2>&1 || :
        fi
        app_version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' \
            "${app_dest}/Contents/Info.plist")
        printf 'Installed Chipacabra %s to %s\n' "$app_version" "${app_dest}"
    else
        data_home="${XDG_DATA_HOME:-${HOME}/.local/share}"
        install -m 755 "${tmp_dir}/gui/chipacabra-gui" "${install_dir}/chipacabra-gui"
        mkdir -p "${data_home}/applications" "${data_home}/icons/hicolor/128x128/apps"
        icon_dest="${data_home}/icons/hicolor/128x128/apps/chipacabra.png"
        if [ -f "${tmp_dir}/gui/chipacabra.png" ]; then
            install -m 644 "${tmp_dir}/gui/chipacabra.png" "${icon_dest}"
        fi
        sed -e "s|__BIN__|${install_dir}/chipacabra-gui|g" \
            -e "s|__ICON__|${icon_dest}|g" \
            "${tmp_dir}/gui/chipacabra.desktop" \
            > "${data_home}/applications/chipacabra.desktop"
        if command -v update-desktop-database >/dev/null 2>&1; then
            update-desktop-database "${data_home}/applications" >/dev/null 2>&1 || :
        fi
        if command -v xdg-mime >/dev/null 2>&1; then
            xdg-mime default chipacabra.desktop x-scheme-handler/chipacabra >/dev/null 2>&1 || :
        fi
        app_dest="${install_dir}/chipacabra-gui"
        printf 'Installed Chipacabra to %s\n' "${app_dest}"
    fi
fi

add_path_profile() {
    profile="$1"
    line="export PATH=\"${install_dir}:\$PATH\""
    if [ -f "$profile" ] && grep -Fq "$line" "$profile"; then
        return
    fi
    mkdir -p "$(dirname "$profile")"
    printf '\n# Added by Chipacabra\n%s\n' "$line" >> "$profile"
}

case ":${PATH:-}:" in
    *":${install_dir}:"*) ;;
    *)
        if [ "$os" = "macos" ]; then
            add_path_profile "${HOME}/.zprofile"
            add_path_profile "${HOME}/.zshrc"
        else
            add_path_profile "${HOME}/.profile"
            add_path_profile "${HOME}/.bashrc"
        fi
        # shellcheck disable=SC2016
        printf '\nAdded %s to your shell profile PATH. Restart the terminal or run: export PATH="%s:$PATH"\n' \
            "$install_dir" "$install_dir"
        ;;
esac

if [ -z "$launch" ]; then
    if ( : </dev/tty ) 2>/dev/null; then
        printf '\nWhat do you want to launch?\n'
        if [ "$cli_only" -eq 1 ]; then
            printf '  1) cpc terminal UI (TUI)\n'
            printf '  2) Nothing\n'
            printf 'Choice [1]: '
            if IFS= read -r choice </dev/tty; then
                :
            else
                choice=""
            fi
            case "${choice:-1}" in
                1 | t | T | tui | TUI) launch="tui" ;;
                2 | n | N | none | NONE) launch="none" ;;
                *) fail "invalid launch choice: ${choice}" ;;
            esac
        else
            printf '  1) Chipacabra desktop app\n'
            printf '  2) cpc terminal UI (TUI)\n'
            printf '  3) Nothing\n'
            printf 'Choice [1]: '
            if IFS= read -r choice </dev/tty; then
                :
            else
                choice=""
            fi
            case "${choice:-1}" in
                1 | g | G | gui | GUI) launch="gui" ;;
                2 | t | T | tui | TUI) launch="tui" ;;
                3 | n | N | none | NONE) launch="none" ;;
                *) fail "invalid launch choice: ${choice}" ;;
            esac
        fi
    else
        launch="none"
    fi
fi

case "$launch" in
    gui)
        printf '\nLaunching %s...\n' "$app_dest"
        if [ "$os" = "macos" ]; then
            open "$app_dest"
        else
            nohup "$app_dest" >/dev/null 2>&1 &
        fi
        ;;
    tui)
        if ( : </dev/tty ) 2>/dev/null; then
            cleanup
            trap - EXIT HUP INT TERM
            exec "${install_dir}/cpc" tui </dev/tty >/dev/tty 2>&1
        fi
        fail "the terminal UI needs an interactive terminal"
        ;;
    none)
        if [ "$cli_only" -eq 1 ]; then
            printf '\nNext steps: run %s tui for the terminal UI, or %s --help.\n' \
                "${install_dir}/cpc" "${install_dir}/cpc"
        else
            printf '\nNext steps: open %s, or run %s tui for the terminal UI.\n' \
                "$app_dest" "${install_dir}/cpc"
        fi
        ;;
esac
