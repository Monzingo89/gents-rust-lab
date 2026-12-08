# Reviewed desktop dependency sources

The current desktop lockfile uses Tauri 2.13 and maintained GTK/GLib packages.
Its active patch is `serde_with` 3.25.0 (MIT OR Apache-2.0); both upstream license
files are retained in `serde_with-3.25.0/`.

Tauri uses the default serde adapters, but the upstream manifest also resolves
the optional, unmaintained `chrono` package (RUSTSEC-2026-0543). This patch removes
that unused dependency and its weak feature references, retaining the default
adapters and maintained `jiff`/`time` integrations. Explicit activation of the
legacy chrono adapter fails at compile time. No active desktop feature uses it.
The package version is preserved and every retained file is hash verified by
`scripts/audit-desktop-dependencies.py`. The desktop audit now denies all
advisories and warnings, with no advisory exceptions.

The earlier GLib 0.18/GTK macro backports were retired when the desktop moved to maintained upstream dependencies. Their exact source and reviews remain available in Git history. No active legacy advisory exception or abandoned standalone development graph remains.
