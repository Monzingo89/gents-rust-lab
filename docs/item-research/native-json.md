# Local structured JSON transport

November 25, 2026. This slice retains the complete
[item-research requirements](requirements.md), CEO ownership and the existing
monorepo/service boundaries. It does not qualify the full research mission.

## Observed failure and changes

Actual worker recovery previously retained only a generic local inference error.
It now includes the existing closed native failure projection: phase, owned
process/port, timestamps, status, byte count, configured generation allowance and
known usage. Backend error bodies, prompts and private reasoning are excluded.
Retry limits, model selection and authority remain with their existing owners.
A bounded actual run observed HTTP 500 with a 133-byte response through this path.

Private native logs independently identified the installed chat parser's format
rejection. Several unconsumed suffixes contained 3,974 closing reasoning tags.
Those counts describe rejected output, not useful text or independently measured
token usage. A token-bias candidate failed a later real task and was removed;
its source and negative results remain in ignored evidence storage.

The existing `LocalRuntime` now uses native `/completion` for local GGUF text
calls that already have a bound JSON schema and zero reasoning allowance. It
reuses the exact admitted `/apply-template` token IDs, schema, temperature and
output limit. Reasoning-enabled, freeform and MLX calls keep their existing chat
path. This follows the installed backend's
[documented native API](https://github.com/ggml-org/llama.cpp/blob/v0.7.0/tools/server/README.md).
No new pool, executor, DI container, model pin, workflow or configuration was added.

The request limits returned fields to content, terminal flags and native token
counts, excluding echoed prompts/settings. Incomplete or context-truncated
responses are rejected. Finished content must parse as one complete JSON value;
there is no prefix extraction, tag stripping, repair or automatic tool execution.
Length-limited content is discarded through the original cutoff path, even when
it happens to contain syntactically complete JSON. Its known usage survives.
Native KV caching keeps its existing backend default and scoped runtime lifetime;
cached-input accounting is unknown on this path. The native cache field is not
treated as the chat API's cached-input usage counter.

## Actual checks and negative task evidence

One frozen, bounded native protocol call returned complete JSON with 97 input
and 29 output tokens. It failed its exact literal-data oracle: the model changed
`literal <think>inner</think>` to `literal </think>`. The failure remains unchanged.
The transport does not replace that text with the expected answer. This case
does not establish literal-copy competence or business-task qualification.

A fresh task run, `eda3c1da-125f-4ff1-a28f-ab955998b505`, reused actual CEO revision 7
and its accepted independent architecture assessment, then used the normal
prepared-intake, approval and governance APIs. The original ask, CSV bytes, four
criteria, private oracle, model policy, grants, 64-call allowance and deadline
were unchanged. There were no new planning/assessment calls or human answers.

The run read the CSV, created its durable batch, passed the first independent
stage review and captured the genuine public page. The native crop rejected its
incorrect source hash. Later recovery asked the owner to confirm the intent and
path of a page capture, although a genuine page had already been captured. The
frozen stop-on-unanswered-question rule cancelled the run. No item crop, visual
review, row outcome or export was produced; the input CSV stayed byte-identical.

The task took about 770 seconds. There were 22 reservations, 19 completed replies
and three rejected output-limit replies, with no observed HTTP parser failures.
Completed replies reported 95,709 input and 3,119 output tokens. The three cutoff
receipts additionally reported 23,140 input and 12,288 output tokens; their content
was discarded. All 22 native receipts reported zero provider fees. Electricity,
hardware and development costs are not measured. This is a failed task, not an
improved completion rate or general runtime/model qualification.

The final whole-JSON guard was added after that frozen task. Its regression tests
pass, and an independent strict decode of all 19 retained completed replies
passes. No second real task was run with this final guard. The task's original
bundle and failure report remain unchanged. Owned shutdown was normal; a later
check found no owned processes/listeners and the original company still healthy.

## Validation and remaining work

Final rustfmt, strict all-target workspace Clippy, 473 harness tests (27 opt-in
tests ignored) and all eleven offline integration checks pass. The earlier
intake-replan tests and the final-binary durable autonomy smoke passed; simulated
worker decisions in those fixtures are separate from the failed actual task. New regressions cover
exact prompt/schema/budget transfer, literal content preservation by the decoder,
unknown usage, omitted echoed settings, terminal flags, full-JSON rejection and
cutoff discard. The failed opt-in literal probe is not counted as a passing test.

All 176 normal first-party Python files pass all 15 fresh Ruff, formatting,
Pyright and mypy checks, including untyped function bodies and the separate
inference/document and media environments. No Python source or checking
configuration changed in this slice. Reproduce with
`python3 scripts/check_python.py`; this result does not claim every optional
runtime/model was executed or that an editor's interpreter state was inspected.

The [slice evidence](../evidence/native-json-2026-11-25.json) retains identities,
check reports, rejected experiments and negative trials. The next concrete work
includes the demonstrated conflict between current-stage instructions and an
assessment asking for an unmet original requirement, redundant source operations,
and accurate source-bound crop selection. Independent visual accuracy, the real
YouTube/ASR workflow, owner session/human-challenge resume, explicitly authorized
notifications and thousand-row qualification remain under the full requirements.
No account action, message, model download, cloud fallback or architecture
migration was performed.

The existing launch command is `npm run company`. Enter tasks at
<http://127.0.0.1:8788/?autoconnect=1> using **Plan with the CEO**; keep the launcher
terminal open for live event logs. The incumbent is an older sealed bundle and
was not restarted to claim current-source execution.
