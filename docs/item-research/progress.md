# Item evidence implementation and Python checks

November 22, 2026. This is an incremental implementation under the complete
[owner requirements](requirements.md), not a completed item-finding mission.
The CEO, current runtime pool, repository, native MCP registry and policy owners
remain in their existing monorepo components. Existing work in the dirty checkout
was preserved; no production-company restart, account action, email or model
inference was performed for this slice.

## Implemented native capabilities

- `table_document`: bounded paged UTF-8 CSV and macro-free XLSX reading, plus
  create/update/delete-row operations that publish a **new derived data file**.
  Separate `table_document:read/create/update_rows/delete_rows` grants apply.
  Source hashes are mandatory for mutations; duplicates, physical row order and
  string identifiers with leading zeros survive. Omitted update fields remain
  unchanged; explicit JSON null clears a cell. The original file is never
  overwritten. Formulas are unexecuted input text; XLSX exports use literal
  strings, and CSV exports escape formula-like strings with a reported apostrophe.
- `image_asset`: inspect actual PNG/JPEG/WebP dimensions, or crop exact source
  pixels into a new PNG under separate inspect/crop grants. Crops bind the source
  hash, apply orientation, strip metadata and explicitly make no identity claim.
- Both use the same owned byte-worker service. Rust owns descriptor-relative
  source reads, policy checks, atomic output creation and receipts. Python gets
  bytes/options rather than model-provided paths. macOS isolation restricts reads,
  private scratch writes, network access and child processes; deadlines/output
  bounds and existing process-group cleanup apply. Unsupported platforms fail
  explicitly rather than running without isolation.

These tools are registered in the native catalog and strict shared schemas.
The subsequent [checkpoint and transcript slice](checkpoints.md) adds durable
row progress, result export, generic fuzzy timestamp leads and four opt-in
runtime procedures. No tools or skills were automatically granted to existing
companies. Native test invocation is not evidence that a CEO has selected and
successfully used them in an approved real task.

XLSX outputs are derived tables, not layout-preserving edits of arbitrary
workbooks. Charts/macros/external workbook links are unsupported. Raw cell values
are used; display-only numeric formatting, such as an Excel numeric cell shown
as `00001`, is not converted into a text identifier. Identity-sensitive inputs
should retain identifiers as text until display-format handling is qualified.

## Python diagnostic cleanup

The fresh first-party baseline checked 172 files: Ruff and all Mypy groups passed;
Pyright reported six worksheet-type errors in the new worker. It now rejects
chart sheets explicitly, uses the read-only worksheet value iterator, and returns
controlled errors for unsafe/malformed XML. Official OpenPyXL stubs were installed
in the target environment as well as the checker environment; no type ignores,
diagnostic exclusions or weakened checking were added.

`npm run check:python` now passes all discovered first-party Python files directly
to Pyright, including files outside the configured directory list. It retains
Ruff checking/format verification and Mypy's unannotated-body/import checks.
The local ignored VS Code settings select the checker environment and enable
workspace diagnostics; shared analysis settings remain in `pyrightconfig.json`.

Install the document/image runtime and analysis dependencies in their existing
environments, without downloading models:

```sh
uv pip install --python .venv-inference/bin/python -r config/item-evidence-requirements.txt
uv pip install --python .venv/bin/python -r config/python-check-requirements.txt
uv pip install --python .venv-inference/bin/python types-openpyxl==3.1.5.20261017
npm run check:python
```

Focused Python fixtures exercise actual spreadsheet/pixel libraries, not a model.
An additional regression first failed because workbook dimension metadata hid
actual rows. The reader now scans actual cells, bounds every row and pads absent
trailing cells with null. Export size is bounded by logical cell bytes before
serialization, including when XLSX compression would hide a very large table.

## Fresh validation

- All **173** first-party Python files pass Ruff, formatting, Pyright standard
  (zero errors/warnings), and all Mypy groups with unannotated-body/import checking.
  The final report is
  `data/python-checks/b50a87df-d14a-4e72-99ea-5eff0176f23a/report.json`.
- **300 Python unit tests passed**: 285 in `.venv-media`, plus 15 document/image
  tests in `.venv-inference`. The document group includes the new hidden-row
  regression, chart-sheet denial, literal formulas, stable duplicate/string IDs,
  explicit nulls, XML rejection, output bounds and actual pixel/metadata checks.
- Full default workspace Rust tests passed: **738 passed, 34 opt-in ignored**.
  That run preceded the final Python reader/output-budget change. After that
  change, strict offline workspace/all-target Clippy and rustfmt passed, as did
  the actual worker isolation regression and all **3** affected native tool
  integrations. The isolation probe verifies denial of unrelated file reads and
  writes, network connections and child-process execution.
- Source hashes confirm no original file was removed. Prior repository-layer
  code/evidence and original evaluators remain intact. `git diff --check` passes.

Commands for the new focused tests:

```sh
.venv-inference/bin/python -m unittest discover -s scripts -p test_item_documents.py
cargo test -p gents-local-mcp --lib service::document_worker::tests --offline --locked
cargo test -p gents-local-mcp --test table_document --test image_asset --offline --locked
```

See [the evidence manifest](../evidence/item-document-python-checks-2026-11-22.json)
for retained successful/failed logs and source identities. These checks do not
exercise a real model, a fresh CodeQL analysis, every optional installed-model
test, a Linux isolation adapter or the full item-research workflow. Provider
runtime inference calls/fees for this slice were zero; development, electricity
and hardware costs are excluded. Python packages were installed in project
environments; no model weights were downloaded.

## Remaining goal requirements

Durable checkpoint/resume/export and generic transcript ranking now have native
fixture coverage; broader progress and its limits are in [checkpoints.md](checkpoints.md).
Governed image/video browsing and source capture, permitted download/captions/local
ASR, model-admitted vision review, credential custody/human challenge handoff,
the remaining runtime procedures, spreadsheet task input and a real CEO trial
remain to be implemented and verified. Existing anonymous browsing and existing email
tools are separate capabilities; their existence does not qualify this workflow
or authorize account creation or notifications.

No real owner inventory, credentials or account approval has been supplied.
Fixtures cannot establish completion of the example 1,000-item mission. Supplied
attributes, including a serial number when present, remain required unless the
owner explicitly chooses a different matching policy. Ambiguous/unreadable
evidence remains unresolved.
