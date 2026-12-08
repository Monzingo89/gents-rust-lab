# Dependency security refresh, December 8, 2026

This merge carries the eight published capability commits after main and repairs the complete declared package graphs before publication. The original uncommitted shared-source refactor is preserved separately for `gents-xmas`.

The audit includes the root Rust workspace, the independent desktop and active vendored development graph, npm development/optional packages, and all five Python environments with resolved transitives. Known JSON, URL, cookie, filelock and yanked-package findings are fixed. The desktop uses Tauri 2.13 and maintained GTK/GLib, replacing the retired backports and their abandoned development dependencies. The only active reviewed source patch removes serde_with's unused unmaintained chrono integration. All Rust advisories and warnings remain fatal; no advisory exception is used.

CI now discovers every tracked Python requirements manifest and audits each resolved environment independently without installing models. It also audits vendored development dependencies, checks the desktop on Linux/macOS, and rejects npm findings down to low severity.

Existing publication blockers were repaired without changing frozen runtime evaluators: Linux-specific unused imports, a complex Rust return type, and conservative network-effect metadata. Exact November source snapshots preserve historical website evidence instead of assigning old receipts to refactored code. The website explicitly dates those examples. Gitleaks exceptions are restricted to reviewed public SHA-256 literals on exact evidence paths; unrelated credential-shaped negative controls remain detected.

Local verification passed 990 Rust tests (44 opt-in tests left unrun), 326 Python tests, 238 Node tests, all eleven bounded integration checks, strict lint, workspace/web builds, the macOS desktop compiler check and preview/production website checks. See [the recorded scope and limitations](evidence/dependency-security-2026-12-08.json). Fixtures do not establish real-model competence. Package scans do not cover arbitrary operator environments or a built container OS image. Linux/fresh-host CI is a separate required merge gate.
