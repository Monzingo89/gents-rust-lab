# Durable item checkpoints and transcript leads

November 22, 2026. This implements another part of the full
[item-research requirements](requirements.md). It does not establish a completed
web/video search, a real-model result or a successful CEO mission.

## Existing owners and new capabilities

`item_batch`, `item_export` and `transcript_match` are native MCP tools, dispatched
through the existing registry/client and company tool loop. The CEO still chooses
models, staffing and methods. No additional executor, scheduler, runtime pool,
database connection provider, DI framework or product-specific workflow was added.

Three typed mappings use the existing repository engine: inventory batches,
source rows and immutable attempt observations. `SqliteAuthority` initializes the
new tables after its existing owner/job-approval checks. Registry holds its
existing immediate transaction through policy admission, checkpoint changes and
canonical audit commit. An audit failure rolls the checkpoint back. Filesystem
publication retains the existing separate uncertain-effect contract.

| Tool | Behavior |
| --- | --- |
| `item_batch create` | Import actual hash-pinned CSV/XLSX bytes into SQLite without a model rewriting the rows. Preserve duplicates, order and string IDs. A stable caller-selected batch id makes an identical repeat idempotent; changed source/sheet/policy requires a new id. |
| `inspect`, `history` | Read bounded source-row pages or complete authorized attempt observations. History orders by monotonic claim version, with `before_version` pagination. Claims/pages carry compact latest summaries, keeping large valid rows within the model/tool packet limit. |
| `claim` | Check out one pending row. An active claim held by another actor is busy. Restart/reopen returns the same holder's token and item; it executes no search or external action. Claims have no automatic expiry/takeover that could replay an uncertain account action. |
| `record` | Append candidate/unresolved/waiting_human observations bound to the exact claim token. Repeating the identical committed request returns that record; changed requests or another actor cannot borrow its token. Observed values and observer identity are retained. |
| `release`, `retry` | Explicitly invalidate a claim or requeue a processed/waiting item, retaining earlier observations. |
| `pause`, `resume`, `cancel` | Creator-controlled checkpoint state. Pause invalidates outstanding claims. Cancelled batches are terminal. Existing owner run cancellation still controls actual execution/processes. |
| `item_export` | Publish a NEW CSV/XLSX result table. Rows join the intact source by source SHA, sheet and source_row. Previews are explicitly truncated; source values remain complete in the original/ledger. Notes/evidence are filtered by observer access, unavailable data remains null, and changed evidence is marked stale. |
| `transcript_match` | Rank timestamped transcript windows against the actual inventory row using token coverage and character-trigram similarity. Return timestamp/excerpt leads, without a model, network call, inferred identity, verified transcript provenance or exhaustive-search claim. |

The bounded internal Python `snapshot` operation imports the complete table;
it is not exposed in the public `table_document` schemas. Source data stays within
the same descriptor-relative read and byte-worker isolation boundary. All three
tools require explicit grants; mixed operations support `item_batch:<operation>`.
Import/export currently uses the existing macOS-isolated document environment.
The source parser's existing bounds and raw-XLSX-value limitations still apply.

## Identity, provenance and privacy

Item IDs bind source hash, selected sheet and source record number, so duplicate
item descriptions remain distinct. All nonempty source attributes are required
literal comparisons. Selecting fewer transcript ranking fields cannot remove an
attribute from review. If a reported observed value differs, a requested candidate
becomes unresolved. Missing/unreadable values remain unobserved. Even all reported
values being equal never makes identity verified.

Pixel references must bind an actual current native `image_asset` receipt,
arguments/result hashes, canonical audit entry and current source/output file
bytes. A forged result or changed image cannot retain current-evidence status.
These checks establish pixel lineage only. A reported URL has
`source_provenance_verified=false`; file/crop receipts cannot prove that a photo
came from a website/video or that it depicts the requested item. Genuine source
capture and independent visual qualification remain required future work.

Source batches are creator/run/current-policy scoped. An actor needs existing
explicit memory-sharing permission to read another creator's input. Observation
bodies independently require sharing permission from their observer, filtered
**before** SQL limiting. Sharing an input does not implicitly share another
agent's notes. Export reports `observation_accessible` and preserves unknown
evidence/status details rather than inventing an approval.

Latest summaries mean the latest **authorized** observation; overall row state
can also reflect another collaborator's inaccessible attempt. These are progress
and reported observations, not a current identity verdict. A creator or the
latest observer may explicitly retry a processed/waiting item, so a collaborating
worker can continue its own attempt after a handoff without assuming the creator's
identity. A waiting checkpoint itself sends no owner notification; actual
challenge interaction still needs the separate owner-handoff capability.

Every call rechecks the source hash and current epoch (control-only pause/cancel
does not require re-reading source bytes). Changed source or policy does not
silently revive old claims or observations. A fresh authorized snapshot is
required; prior records remain retained. Carrying accepted progress across a
policy change would require explicit source-bound revalidation; it is not
implemented by relabeling an old epoch.

## Runtime procedure discovery

Four procedures are embedded in the existing runtime-approved catalog under the
opt-in `item-research` domain:

- `inventory-read`
- `inventory-write`
- `inventory-row-delete`
- `item-checkpoints`

Native skill_list/skill_read exposes them only after the actor's actual
assignment. They add no execution grant and no instructions to unrelated global
job contexts. Current policy filtering still applies to the tool catalog used by
the harness. Read/write/row-deletion procedures use separate operation grants;
there is no permission to delete input files or history.

## Validation scope

Tests exercise a 1,000-row source, unique identities for duplicate records,
reopen and actual native process exit/restart, one active claim, explicit human
wait/retry, cancellation, literal serial mismatch, retained observed values,
receipt forgery, changed pixels, new-file export, source/run/actor/epoch denial,
audit rollback, large row packet bounds and procedure assignment without grants.
Two regressions first reproduced oversized retry packets and unintended
cross-observer reads, then passed after compact summaries and observer filtering.

These are actual native tools and local libraries driven by fixtures. They do
not measure real model competence, public-search recall, vision accuracy, browser
behavior, downloaded-video rights or a successful CEO item-finding task. Fresh
command outcomes and source identities are retained in the slice evidence.

Fresh results: **10 inventory integration tests**, **3 existing document/image
integrations**, **84 native library tests** (3 opt-in ignored) and **16 Python
document tests** passed. All **173** first-party Python files pass Ruff, formatting,
Pyright and Mypy. Strict offline workspace/all-target Clippy and rustfmt pass.
The eleven-check offline orchestration baseline passed in **149.90 seconds**;
it preceded the final latest-observer retry adjustment, whose affected native
tests and strict Clippy passed afterward. No real model task was run.

The [evidence manifest](../evidence/item-checkpoints-2026-11-22.json) retains
source hashes, successful checks and failed regressions/fixture corrections.
The source-scale fixture imports 1,000 rows and claims two distinct rows; it is
not a measurement of finding 1,000 real items. Runtime provider inference fees
initiated by these checks were $0; development, electricity/hardware and unrelated
company activity are excluded. Model context and peak memory remain unmeasured.

## Still required for the owner goal

Image-capable public browsing, genuine page/frame capture, video seeking,
permitted downloads/captions and locally admitted ASR, independent vision review,
owner credential/session custody and CAPTCHA/2FA handoff, spreadsheet task upload,
and a bounded real CEO trial remain incomplete. Optional account creation/email
needs the owner's actual scope and approval. No such action was performed here.
Owner-selected non-identity columns or normalization policies also need a frozen
owner contract; models cannot weaken required attributes themselves.
