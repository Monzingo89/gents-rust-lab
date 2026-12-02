# Shared services and Python diagnostics

Inspection and checks: November 21, 2026. Work remains in the existing Git root and preserves the owner's prior changes. This is a monorepo: `crates/harness` (orchestration and model adapters), `mcp`, `config`, Python helpers and `web` are tracked together. Root Cargo membership is still `crates/harness` and `mcp`; `src-tauri` remains excluded with its own package, and the frontend remains its existing npm package. No Git metadata, external repositories or component boundaries were moved or removed. See [the boundary audit](174-monorepo-architecture.md).

## Ownership and injection

The repository already has meaningful services, including `RuntimePool`, model pins, native MCP governance and persistence. This slice extends those owners and consolidates specific repeated code rather than adding a DI framework or a universal application service.

| Shared behavior | Owning implementation | Callers and construction |
| --- | --- | --- |
| Loopback owner API transport | `scripts/company_client.py` | `gents.py` constructs one client for network commands and passes it to handlers. Inbox and scheduler construct one per process. Experiment `LoopbackAPI` retains its stricter origin, canonical encoding and 8 MiB response profile through the same client. An opener or callable request port can be injected for tests. |
| Native model identity/capacity admission | Existing `crates/harness/src/model_pins.rs` | Application startup constructs the service with the existing native memory probe. Architecture review, coordination workers and final review receive references. Standalone native probes construct scoped instances. Model identity caching stays with this service; capacity and security metadata are rechecked. |
| Owned SQLite row/column contracts | Existing `scripts/local_sqlite.py` | Constructor-injected row factories preserve tuple/custom result types. Scheduler and curriculum journal use the constructor. Required-row reads and JSON/TEXT/INTEGER column decoding now fail clearly on missing or incompatible data. The existing native bridge still owns SQLite execution and connection lifetime. |
| Repeated owned MLX loader options | `load_owned_model` in `scripts/train_role.py` | Initial load, rebase evaluation and adapter reload share the same local trust flags and two-item result check. The installed loader is explicitly passed in. |
| Owner requirements versus repair diagnostics | `ceo_planning::requirement_messages` | Architecture review, contract facts, guided frozen intake and legacy task-request migration use the same transcript selection. Original requirements/clarifications retain their order and whitespace; repair diagnostics remain in the journal and planning conversation. |

The transport performs no retries; existing scheduler/controller ownership of ambiguous dispatch and polling remains intact. HTTP failures retain their status, response stream and cause, with a safe contextual note. It blocks redirects/proxies/remote origins and validates object responses. The service handles neither model choices nor tool authority. Rust still owns CEO selection, orchestration, current grants, budgets, cancellation, cache policy, runtime concurrency and event persistence. No new transport, executor, scheduler, runtime pool, grant or cloud fallback was introduced.

The new pin regression checks warm-cache capacity drops, changed bytes, invalid provider admission and integer overflow. Existing cache tests still cover changed identity and unsafe root permissions. This verifies admission behavior without claiming synthetic model bytes are executable models.

Additional ownership checks retained these boundaries:

- Configuration: `main.rs` loads and validates the Rust application configuration once; `scripts/company-env.mjs` already owns launcher environment loading/reload precedence. Python model/package metadata and frozen experiment manifests have different schemas and custody checks. They are not interchangeable application configuration loaders.
- Connections, parsing, timeouts and errors: the shared owner HTTP client replaces the four repeated owner-transport implementations. Native MCP stdio/SSE remains in the existing Rust client/transport modules; public-web requests retain their separate network/privacy boundary. The SQLite bridge retains a single owned child per connection and never reconnects/replays uncertain requests.
- Retries: `mcp/src/task_engine/workflows.rs` owns bounded workflow repairs; the scheduler retains its durable occurrence identity and admission reconciliation. `CompanyClient` adds no retry loop. Runtime readiness/loading stays in `RuntimePool`/`LocalRuntime`, preserving cancellation while queued and owned shutdown.
- Caching: shared model pin caching verifies identity, while `task_frontdoor.rs` and the task-engine repository enforce scoped answer-cache identity, freshness and invalidation. These have different security/lifecycle contracts and remain separate owners.
- Events: Rust persistence/`observability.rs` owns execution records and their scoped projection. `scripts/company-events.mjs` follows those records as sanitized terminal metadata; building modules consume the existing runtime events. Terminal privacy projection and authoritative event persistence are deliberately distinct responsibilities, with no additional Python event ledger.

## Python cleanup and repeatable checks

The initial correctly configured Pyright standard pass found 293 errors across 166 first-party files; Ruff reported 37 remaining errors. Enabling Mypy's checking of unannotated bodies subsequently exposed 103 additional diagnostics in the main group, plus findings in independently checked fixtures. All current 170 first-party Python files now pass the configured checks.

Concrete fixes include optional rows/pipes/processes and polling results used before availability was established; SQLite row-factory typing and shared column parsing; incorrect callback override names; an accidental `unittest.TestCase.run` override; actual MLX loader/result contracts; variable names reused for incompatible values; and loop callbacks capturing the wrong iteration. Known JSON protocol/configuration documents are annotated at their serialization boundary; their existing schema validation remains with the owning Rust/Python service. Concrete local records and containers retain narrower types.

The sandbox child now installs its original CPU, output-file, descriptor and core limits in trusted isolated Python startup before importing candidate/tests, replacing `preexec_fn`. Seatbelt, parent monitoring, deadlines and all acceptance assertions remain. A regression checks the limits from candidate import. CLI error boundaries retain private error envelopes and exception causes; unexpected programming errors are no longer swallowed by the narrowed recovery handlers.

From the Git root, with the existing runtime environments installed:

```sh
uv pip install --python .venv/bin/python -r config/python-check-requirements.txt
npm run check:python
```

The command runs Ruff checking/format verification, Pyright standard, and Mypy with `--check-untyped-defs --follow-untyped-imports`. It uses `.venv` only for development tools, `.venv-inference` for inference/document imports, and `.venv-media` for media imports. It preserves virtual-environment executable paths instead of dereferencing their symlinks to a base interpreter. Duplicate fixture module names are checked separately. Ignored `.python-analysis` aliases point to actual tracked fixture sources, not stubbed replacements. Root `pyrightconfig.json` also supplies those paths to editor analysis. Official typing packages replace old import suppressions; no first-party Python `type: ignore` or `noqa` remains. The optional Markdown dependency is declared in `config/document-requirements.txt` and was installed only in the project inference environment; the global interpreter was left unchanged.

Checks capture bounded subprocess logs under ignored `data/python-checks/<id>/`. They import no model runtime and dispatch no inference. The checker reuses `local_evaluate.run_check` for owned subprocess lifecycle handling. Generated aliases, caches, environments, models, secrets and build products remain ignored.

## Validation and limits

- Ruff safe fixes/formatting applied; final Ruff check and format check pass for all 170 files.
- Pyright standard: zero errors/warnings. Mypy with unannotated-body/import checking: all groups pass for the same 170 files. Report: `data/python-checks/ac51b20c-c9fa-4df2-8ca7-1c282088b8d6/report.json`.
- Python unit tests: 285 passed in the media environment; all 4 document tests passed separately in the inference/document environment. The first combined run exposed two missing PDF dependencies in the media environment; using the correct document environment resolved those test-environment errors. No tests were skipped to obtain this result.
- `cargo fmt --all --check`, strict offline workspace Clippy for all targets and `git diff --check` pass. Final workspace tests: 715 passed, zero failed, 34 opt-in tests ignored. Installed optional platform/model tests were not enabled wholesale.
- All eleven bounded offline integration checks passed, including cache/scope invalidation, grounded and workflow routing, native MCP stdio/SSE, lifecycle/recovery and building-screen events. Fixtures exercise actual control-plane/tool transports with mock workers; they do not establish real-model task competence. A final rerun and source identities are recorded in [the evidence](evidence/services-and-python-checks-2026-11-21.json).

Historical observer/public-research evaluator helpers received type/closure fixes while preserving their expected values and acceptance assertions. Their bytes changed. Existing historical acceptance/source hashes were not rewritten to claim fresh qualification; any use requiring those exact source identities needs a separate independent requalification. Pre-existing source/evidence hash discrepancies are not repaired by a lint pass. Optional audio training, every installed model, browser visual behavior, container deployment and fresh CodeQL analysis are outside these executed checks.

## Real local task trial

The existing command remains **`npm run company`**. Task input is <http://127.0.0.1:8788/?autoconnect=1>; use **Plan with the CEO**. The launch terminal follows real persisted event metadata; detailed results stay in the authenticated UI. No duplicate `company:local` command was created.

Started the actual local company and submitted one bounded arithmetic-to-file request using the shared Python client and exact prepared native input. Planning ID: `853fbe4c-8767-4375-a1fb-f5d3fa7b8370`. Three retained planning calls ran against installed local models. After two structural failures, the existing policy switched from Qwen3-8B Admin Judge to Phi-4. All three proposals referenced an unnecessary transformation and failed the unchanged unused-native-source contract check. Live logs contain their requested/dispatched/received events and actual native receipts. Reported provider inference fees were $0; electricity/development costs are excluded.

No worker was approved or dispatched, and no real-task MCP tool completion was verified. The original evaluator/governance gates were preserved. Private trial records are in `data/service-layer-verification/`; this negative trial is not successful end-to-end evidence. The remaining decision is local CEO/model-policy qualification for a valid plan, followed by the independent architecture/owner gates and a real worker/tool trial. No new model download, manual staffing substitution, model pin override or evaluator relaxation was used.

### Prepared-component follow-up and requirements projection

A second task selected the existing owner-visible `allocate_cents` component with exact prepared arguments and requested only `allocation.json`, native readback and a normal final reply. Its source/API integrity was checked through the existing component catalog; historical qualification remained labeled a fixture snapshot, not current task acceptance. The independent expected JSON was frozen outside model context. Planning ID: `dfde2b16-5702-4eb9-8552-63d31433c3a1`.

The CEO initially proposed an invalid result pointer and an extra `report.txt`. Those proposals were retained and not approved. After bounded feedback, the existing selection policy switched to Phi-4 and produced a valid single-output proposal, choosing Engineer Gent (its existing Qwen3-Coder-30B worker configuration). Neither staffing nor model selection was supplied by the verifier.

Architecture review exposed a concrete projection mismatch: it included `planning_repair` messages as ordinary user requirements, whereas frozen intake and native contract facts excluded them. A regression first failed on that exact difference. The shared requirements selector now resolves the duplication across all four consumers; all 431 harness tests pass, including the new regression. Planning still receives tagged repair diagnostics. Architecture/judge instructions, verdict validation and execution gates were unchanged.

A fresh assessment used the same proposal and proposal SHA with two actual requirement messages instead of four mixed requirement/diagnostic messages. The local CEO again recommended one ordered agent; the independent judge agreed with that architecture/count but returned **revise** about scope/verification. Assessment ID: `06738a92-9b03-46d7-a2c8-2d9401cdad6e`. That is still `review_required`, not acceptance. Four planning turns and two three-call architecture assessments were retained for this follow-up, including all failed/rejected results. Private records: `data/service-layer-owned-trial/`.

Both trials used the existing launcher and actual installed local inference with native receipts and streamed terminal events. The shared model-pin service was exercised by the real architecture calls. No worker run, task MCP invocation, output artifact or successful real-task completion was established. The remaining live qualification gate is explicit; a service refactor does not authorize overriding the judge, broadening grants, changing model policy, or rewriting the task's frozen criteria to manufacture a pass.

No architecture migration is required for these changes. Larger grounded-vs-RAG retirement, Open WebUI ownership and any model-policy/qualification migration remain separate work under the [bounded backlog](162-local-execution-baseline.md).

## Fresh Python diagnostic check, November 27, 2026

Rechecked all 179 Git-discovered first-party Python sources, including current
untracked additions. `npm run check:python` passes all fifteen checks: Ruff,
format verification, Pyright standard, and all Mypy groups with unannotated-body
and untyped-import checking. A separate Pyright run using only the root project
configuration also analyzes 179 files with zero errors, warnings or information
diagnostics. Ruff safe fixes and formatting make no changes; the before/after
source hashes match. No checking rule, dependency, source file or evaluator was
changed for this verification.

The existing Python tests pass: 298 in `.venv-media` and 20 document tests in
`.venv-inference`. My initial verification invocation omitted `PYTHONPATH=scripts`,
causing test import errors. That failed report is retained; restoring the existing
module search path makes the unchanged tests pass. These runtime environments
use Python 3.12.13; the development-check interpreter in `.venv` uses 3.15.0, while
the configured source language target remains Python 3.12.

Read-only VS Code workspace storage identifies this Git root, and its selected
interpreter matches `.venv/bin/python`. The language-server log records loading
this root's `pyrightconfig.json` and discovering 179 sources. Those observations
do not inspect the live Problems panel or prove that every editor diagnostic is
cleared. No specific remaining editor error has been reproduced; a diagnostic's
message and file path are needed to trace any difference. Do not infer that every
optional model/training entrypoint has been executed from static and unit checks.

See [the portable verification record](evidence/python-recheck-2026-11-27.json).
Detailed logs remain in ignored `data/python-checks/`; the wider platform goal
and its outstanding execution qualifications remain open.

### Current verification, November 28, 2026

Rechecked the current 179 first-party Python files after the additional planning
work. All fifteen configured Ruff, formatting, Pyright and Mypy checks pass.
Direct root-project Pyright also reports zero errors, warnings and information
diagnostics. Ruff safe fixes and formatting leave every Python source hash
unchanged. All 298 media-environment and 20 document-environment tests pass with
the existing `PYTHONPATH=scripts` and installed environments. No diagnostic was
suppressed and no Python source, dependency or checking rule changed for this
verification.

The live editor Problems panel was not inspected in this verification. An exact
remaining message and file path would allow comparison with these reproducible
checks. Optional model/training entrypoints remain outside this evidence. See
[the current verification record](evidence/python-recheck-2026-11-28.json).

The latest current-source rerun also passes all fifteen static groups and all
318 tests. Ruff safe fixes and formatting change no Python bytes. Logs:
`data/python-checks/e26d39de-5dfa-4fe5-9f5b-f47cb3f18326/report.json` and
`data/python-checks/73c6bf3a-c683-40b7-9ceb-d124eaf6ecfc/report.json`.
A subsequent live VS Code inspection shows five Rust diagnostics and no Python
diagnostics in the unfiltered Problems panel. One unsaved Rust buffer is
preserved; disk checks do not establish the contents of that buffer.

### Current runtime split verification, November 30, 2026

The current source passes `npm run check:python` for 181 first-party files and
all fifteen configured Ruff, formatting, Pyright and Mypy checks. The current
report is `data/python-checks/c0b311e7-2b72-48b6-8fbd-ba75304c318f/report.json`.
A first
combined `unittest` discovery from the development-only `.venv` ran 302 tests:
299 passed and three errored before test bodies because that environment does
not install the optional `torch`, `numpy` and `openpyxl` runtime packages. This
is an unsupported mixed-environment invocation, not a source diagnostic.

The supported split previously passed all eight audio tests in `.venv-media` and
all 16 document tests in `.venv-inference`; the other 299 dependency-independent
tests also passed in `.venv`. Python bytecode compilation for the first-party Python
trees passes. No dependency was installed, no checker was weakened, and no
model or network call was made. See the portable record in
[the runtime evidence manifest](evidence/python-runtime-check-2026-11-30.json).

The canonical test command is now `npm run test:python`. It routes the 294
dependency-independent tests through `.venv`, the eight audio tests through
`.venv-media`, and the 16 XLSX/document tests through `.venv-inference`; all
318 pass. Running every test pattern through `.venv` remains an unsupported
mixed-environment invocation and still reports only the three expected missing
optional imports. No test is skipped and no diagnostic is suppressed. A live
VS Code Problems-panel check currently reports no workspace problems; that
editor observation complements, but does not replace, the reproducible checks
above.

### Current-source CEO completion smoke, November 30, 2026

An isolated current-source harness accepted the same owner-preserved free-text
task through the real CEO planning endpoint, retained a rejected local 4B
proposal, then accepted the next local CEO proposal after the existing fixed
schema checks. The host froze that ready proposal through the existing company
intake, approval and governance boundaries and admitted the real ordered company
run. The run emitted local inference start/end, authorization, stage acceptance,
completion-review and terminal events and finished `completed` with zero
provider cost. No external service, cloud fallback, tool, file or network
operation was used. The portable record is
`evidence/ceo-adaptive-completion-2026-11-30.json`.

This is evidence for one bounded no-tool CEO-to-completion path, including a
model-output rejection and retry. The test driver supplied the owner approval
and policy installation after planning; it does not qualify dynamic tool
provisioning, a worker MCP task, or the full browser approval path.
