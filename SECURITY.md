# Security policy

## Supported versions

There are no supported releases yet. The project is personal-first and pre-1.0.

## Reporting a vulnerability

Please report privately through GitHub Security Advisories:

<https://github.com/Xopoiii/Chipacabra/security/advisories/new>

Do not open a public issue for a vulnerability.

## Trust rules for updates

Chipacabra runs installers, which makes it equivalent in power to a downloader. Any
installer it downloads must be verified before execution:

- SHA-256 against the checksum published by the provider when one is available;
- Authenticode signature via `WinVerifyTrust` on Windows;
- mandatory SHA-256 for Linux downloads (Linux hosts and WSL assets); Linux
  distribution packages are trusted through their repository signatures;
- refuse to run anything that cannot be verified, and explain why.
- Chipacabra never runs as root on Linux: privileged package-manager commands are
  elevated one at a time with `sudo` or `pkexec`.
- AUR packages (Arch Linux) are unverified user-submitted build scripts. Chipacabra
  delegates them to the chosen `paru`/`yay`/`pikaur` helper only inside an interactive
  terminal, as the regular user, without bypassing the helper's review prompts. AUR
  updates are never eligible for unattended runs, terminal output is not persisted by
  Chipacabra, and root refuses AUR helper execution.

Profiles (`apps.toml`) are machine-local state and are never committed to this repository.
A profile pulled from someone else's repository is executable input: treat it like code.

GitHub credentials are stored in the macOS Keychain or Windows Credential Manager via
`cpc auth login` or the GUI Settings panel; `GITHUB_TOKEN`/`GH_TOKEN` remain environment
fallbacks. Tokens and other secrets are never written to the profile, logs, diagnostics
or synchronized files.
