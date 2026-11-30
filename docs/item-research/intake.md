# Spreadsheet input through the existing CEO interface

November 24, 2026. This slice advances the complete [item-evidence goal](requirements.md).
It does not qualify a thousand-item research run, visual identity, authenticated
marketplace access or YouTube matching.

## Exact document handoff

The existing **Plan with the CEO** attachment chooser now accepts UTF-8 CSV and
macro-free XLSX alongside its existing flat JSON tables. Up to eight plain ASCII
filenames and 8 MiB combined are accepted. JSON retains its previous 8,192-byte
per-file and 32,768-byte combined limits. Spreadsheet byte encoding never passes
through text decoding or a model-generated rewrite.

The authenticated planning endpoint validates document bytes with the existing
confined byte worker before opening its planning writer transaction, on a blocking
thread rather than an async runtime thread. CSV inspection reports columns and
row count, not cell values. XLSX inspection validates the archive and lists sheets;
it does not mistake a cover sheet for a rectangular inventory. The execution actor
still selects the actual data worksheet. Existing parser, archive/XML, cell,
10,000-row and 64-column limits remain in force.

Exact bytes stay in the existing owner-side attachment table. The compatible
encoded representation needs no database migration. Planning receives manifests:
filename, format, byte count, SHA-256 and bounded document metadata. It receives no
inventory rows. CSV/XLSX attachments do not create fixed JSON source graphs or
automatically grant tools. The CEO chooses staffing, models and workflow through
the existing policies; its proposed plan remains subject to all normal gates.

Approved admission compares the frozen manifests with retained bytes and stages
them through the existing confined workspace adapter. Shared owner staging now
supports binary bytes and uses exclusive creation, with complete hash/size readback.
Existing matching partial work is reusable. A conflict, symlink or changed source
fails without overwriting it. Frozen source mutation protection remains in force.

## Registry and factory integration

Operation grants are derived from the registered input schemas. The CEO can
request `table_document:read` separately from create/update/delete. The guided
factory explicitly recognizes the reviewed inventory, capture, transcript and
local-transcription capabilities, with unsupported isolation platforms reported
as unsupported. This catalog inspection installs no grants and downloads nothing.

Both native-source validation and decoder construction now consult the existing
operation-level read-only policy. The decoder previously omitted the spreadsheet
reader even though its read operation was valid at runtime. A regression checks
the actual permitted operations and compiles a read-only document-to-artifact
contract through the native binding validator. Edit/delete/capture operations
remain excluded from read-only sources. JSON readers are rejected for retained
CSV/XLSX documents instead of failing later during execution.

Planning omits repeated native implementation paths, runtime construction metadata,
phase metadata and zero-cost labels. The two identical large task-status result
schemas use one local definition. Every tool and complete input/result contract
remains represented; tests expand the references and compare against the original
registry. Fixed-input graph catalogs retain their existing selection semantics.

## Local lifecycle and interface

`local_trial.py` can use the launcher's existing sealed native bundle construction,
validation and probe. It records that exact executable set before model work and
retains instance-bound readiness and owned process-group cleanup. Existing probe
callers retain their default. Trial auto-resume, scheduler and paid/cloud fallback
are disabled; offline model settings are explicit. No new launcher, executor,
model pool, DI container, Cargo crate or third-party dependency was introduced.

The command remains:

```sh
npm run company
```

Task input is <http://127.0.0.1:8788/?autoconnect=1>, **Plan with the CEO**.
The launch terminal follows actual event metadata. New spreadsheet attachment
support requires an updated harness process. The UI checks that capability and
reports an older connected harness before posting binary attachments; existing
JSON attachments remain available. The incumbent process on port 8788 was not
restarted or stopped by these trials.

## Evidence and remaining work

The [evidence manifest](../evidence/inventory-intake-2026-11-24.json) records checks,
source identities, retained failed trials and the current real CEO outcome.
Native default tests, browser mechanics and actual model execution have separate
evidence scopes. A successful file chooser is not a successful agent task.

The browser chooser preserved all 17,016 bytes of a synthetic 1,000-row CSV and
reported no page errors against a sealed no-inference fixture host. Python checks
cover all 176 first-party files; 308 Python unit tests passed across their existing
environments. The UI helper/execution tests, native document integrations, default
harness tests, formatting, strict workspace/all-target Clippy and frontend build
were also exercised. Optional installed-model tests are not enabled wholesale.
An actual sealed HTTP fixture accepted a 1,040,152-byte planning body through the
extractor and then correctly refused mock CEO inference; a body over 20 MiB was
rejected with HTTP 413. Neither size probe created a task.

Initial real CEO attempts exposed a prompt-size rejection, invalid native-source
choices and a decoder construction error. Those records are retained. No manual
staffing substitution, model pin override, acceptance relaxation, account action,
email or cloud inference was used to turn them into passes. Their measured usage
and subsequent results are recorded in the evidence rather than inferred from a
green fixture suite.

The final retained outcome is **not an accepted task**. Four completed local
Qwen3-8B planning calls reported $0 provider fees. One earlier request was rejected
before inference for context size; another received a backend parser error with
unreported usage. The repaired decoder subsequently permitted the correct CSV
reader and JSON projection, but the CEO omitted required writer permissions and
then duplicated the output artifact. Both proposals failed the original gates.
All three disposable company stores contain zero execution jobs. No architecture
assessment, worker or tool execution was authorized by those proposals. The trial
processes exited cleanly; the incumbent company remained running.

All eleven bounded offline baseline checks passed after the final code changes.
These fixtures establish the listed lifecycle, routing, cache, MCP and UI-event
contracts, not a successful inventory task. The default harness suite passed 441
tests with 25 opt-in tests left ignored; 8 affected native library tests and 3
document/image integrations passed separately. Broader optional model and
cross-platform checks are not claimed.

The original image-identity quality failure remains unqualified. Full inventory
execution, the remaining model-tool integration, real public/YouTube task evidence,
credential/session custody, human challenge resume, authorized notifications and
live native progress forwarding still require implementation or verification under
the unchanged complete checklist. No owner inventory or account credentials have
been supplied.
Mixed fixed-JSON source graphs plus CSV/XLSX documents, other configured model
context sizes, and completed tool execution from these new attachments are not
qualified by this slice.
