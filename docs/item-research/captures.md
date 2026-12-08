# Public source pixels and Python verification

November 22, 2026. Another bounded implementation slice of the full
[item-evidence goal](requirements.md). The goal remains active. This does not
establish a successful CEO mission or completion of the example 1,000-item list.

`public_capture` now publishes actual anonymous page screenshots and actual
decoded video frames through native MCP. `capture_read` reads retained source
metadata. They reuse `Registry`, its detached admission/revalidation service,
the existing process-group/watchdog owners, descriptor-relative workspace I/O,
canonical audit and the injected repository engine. No second executor,
database provider, model pool, DI container or fixed agent workflow was added.

The root Cargo workspace still owns `crates/harness` and `mcp`; the separately
excluded desktop package and npm frontend retain their boundaries. All new source
is inside the same Git root. Installed Playwright/Chromium/Node are third-party
dependencies, including the reused headless-shell SDK cache outside the root.
No external repository, Git metadata, weights or component history was moved.
New first-party files remain unstaged alongside the owner's existing work.

## Capture and source binding

- The disposable macOS browser has no direct IP-socket egress. Its trusted Node
  controller fulfills admitted public HTTPS requests through the existing
  address-pinned transport. Every DNS answer must qualify. Service workers,
  WebSockets, downloads, permissions, caller flags and caller scripts are denied.
- Contexts are anonymous and do not forward cookies, bearer credentials or
  referer headers. Normal GET/HEAD and finite YouTube read API endpoints are
  admitted; account/form mutation is unavailable. HTTPS URLs must pass the
  existing persistence/privacy check as well as network admission.
- Each call bounds time, requests, response bytes and screenshot pixels. Reads
  are serialized so concurrent page resources cannot spend the same remaining
  byte allowance. The shared transport retains its old default per-response
  limit and accepts a smaller remaining allowance.
- Page captures retain actual document response URLs/statuses/body hashes,
  capture time, loaded-image counts and image bytes. A script-changed displayed
  location is separate from the last actually fetched document URL. Captured
  denial/challenge pages report unavailable HTTP access; they are not item finds.
- Video capture actually plays, pauses, seeks, waits for decoded pixels and
  captures the selected visible video element. Observed time must match the
  requested position within 300 ms, and playback must be paused. This is not a
  promise that an arbitrary marketplace or YouTube video will permit access.
- First-party controller/network/profile sources and package-lock bytes must
  match compiled inputs. Node/browser binaries are hashed, checked again before
  delivery and recorded with support hashes. Installed dependencies, OS libraries
  and the trusted host remain separate from these bounded integrity checks.
- Public browsing releases the shared SQLite writer lock. Before publishing a
  new PNG, the existing detached service rechecks the same approval, current
  policy, active job and grants. Publication never replaces an existing/frozen
  input. Filesystem and database commit retain the existing uncertain-effect
  contract: inspect intents, output hashes and receipts before retrying.

`PublicCapture` is one typed mapping in the existing engine. Reads recheck current
run/epoch/sharing, canonical receipt, metadata/result hashes, the metadata and
artifact fields bound into that receipt, and current complete PNG bytes. No
credential or absolute host-runtime path is added to model packets.

Inventory observations now accept actual `public_capture` envelopes as well as
existing `image_asset` envelopes. A crop inherits provenance only from an
accessible canonical capture with the exact source path/hash. History and export
revalidate that lineage. A caller-reported URL remains unproven. Every supplied
nonempty attribute remains required, literal mismatches stay unresolved, and
`identity_verified` remains false.

The native client now admits the capture's explicit runtime requirement and
100-second outer call bound around its 75-second execution limit, passing only
the relevant trusted host runtime settings. Document/image tools declare a
30-second client bound around their existing 20-second worker limit. These do
not expand task budgets or grants. `public-item-capture` is an opt-in procedure
in the existing item-research domain; adding its catalog entry installs no grant.

The container build stage also copies the newly embedded support inputs. A
staged check resolves all 126 literal Rust include paths inside those inputs.
This is source-layout validation; a Linux container build/runtime is unverified,
and public capture currently fails explicitly without the macOS adapter.

## Evidence and limits

The [slice manifest](../evidence/public-capture-2026-11-22.json) records current
checks, source identities, retained trials and failures. Synthetic playback and
native OS syscall tests are distinguished from actual public-network captures.
The public native trial captures Wikipedia's Playing card page with loaded
images, then exercises crop/receipt linkage, shared/unshared actor reads, forged
source rejection and stale-image rejection. It is infrastructure evidence, not
an exact-item search, a public YouTube playback result or a CEO/model trial.

All 174 first-party Python files pass Ruff, Ruff formatting, Pyright standard
and Mypy with unannotated-body/import checking. All 301 unit tests pass using
the existing environments: 293 in inference/document and 8 in media. The first
combined run failed because its audio test needed the media environment's
PyTorch; no test was skipped or diagnostic suppressed to resolve that error.

Run static checks from the monorepo root:

```sh
.venv/bin/python scripts/check_python.py
```

Remaining work includes permitted video downloads/captions/local ASR, admitted
independent local visual review, owner credential/session custody, human challenge
handoff/resume, explicitly authorized notifications, spreadsheet task intake and
an actual bounded CEO trial. There is no new account/email authorization, cloud
fallback, model download or implicit production-company restart in this slice.

The existing local startup remains `npm run company`; its task UI and live
terminal events are at `http://127.0.0.1:8788/?autoconnect=1`. Fresh runtime tools
still require a current build and explicitly approved task grants. This slice
does not claim that the incumbent running company has adopted those changes.
