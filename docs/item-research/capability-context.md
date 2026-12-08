# Bounded capability context and exact contract retrieval

The preceding [discovery check](discovery-catalog.md) retained a failed
human-question smoke. Its worker never reached a provider: the complete
capability repository exceeded the existing 40,000-byte packet budget even
before adding the task. Recovery observations could not repair that input size.

Large capability sets now use an explicitly labeled discovery index. Each entry
retains its ID, effect/access metadata, current granular grants, a 160-character
description preview, argument encoding and a hash of its complete compiled
contract. The new `tool_describe` operation retrieves one complete contract and
input schema from the existing phase-scoped capability repository:

```json
{"action":"tool_describe","arguments":{"name":"public_capture"}}
```

This is a native tool in the existing MCP registry. Governed calls require both
`tool_describe` and a current grant for the requested capability. The same
canonical helper serves legacy jobs without an installed native policy through
the existing harness controller; those results have no fabricated MCP receipt.
The asynchronous task service retains its separate typed catalog.

The index is used only for capability sets larger than 16,000 bytes when the
current set includes contract retrieval. Narrow assignments retain their full
contracts. A governed assignment without the retrieval grant retains complete
contracts and still fails normal context admission if oversized. No grant is
installed automatically. A contract hash identifies the compiled description
and input schema, not permission; current actor/phase/epoch and execution checks
remain authoritative.

Full schemas, native validation and decoder constraints remain unchanged.
Task requirements, criteria, exact requests, current grants and verified
handoffs are not abbreviated by this change. Existing optional-history
compaction and final native tokenizer admission still apply. No packet or model
context limit is increased. Workers may request a needed contract or reuse a
retained matching contract; discovery does not impose a task workflow or choose
a model.

Executive recovery also stops repeating description strings that exactly match
the current runtime capability repository. Unknown descriptions and augmented
objects remain in its packet. The host retains its full action-validation
catalog; only the redundant prompt copy changes. A regression keeps the full
recovery task, criteria and observations within the same budget.

## Measured checks

The compiled worker capability repository, before task-specific SDK filtering,
contains 64 entries. Its serialization is 53,429 bytes in full and 23,883 bytes
as an index. These are metadata byte counts, not token, memory or throughput
measurements. Regression coverage retrieves every indexed contract and compares
all canonical fields and hashes. Separate coverage preserves a full task and
criteria under the unchanged worker budget, checks another actor's denial and
revocation/stale-epoch rejection, and exercises actual native stdio retrieval
and its actor-bound receipt.

The original `scripts/autonomy_smoke.py` now passes without assertion or fixture
changes. It exercises durable questions, restart, cancellation/resume, stale
answers, admin denial and uncertain-email intent without replay. Its model
decisions are explicitly simulated; its file/shell/control-plane operations are
real. It does not prove account access, CAPTCHA/2FA completion or browser-session
resume. The earlier failed runs are retained.

One initial package-wide filtered command passed its four matching library
tests but timed out starting unrelated test executables. A retained sample
observed `_dyld_start`; no test assertion failed in that command. Focused library
and native integration checks are recorded separately. That timeout is not
reclassified as a passing package/platform suite.

Final verification passed 466 harness tests (26 opt-in cases ignored), 104 MCP
library tests (four opt-in cases ignored), 48 affected native integration tests
including the two new lookup cases, 32 Python broker tests, strict
workspace/all-target Clippy, rustfmt, all eleven fixed offline baseline checks
and the unchanged attention smoke. All 176 first-party Python files also passed
Ruff, formatting, Pyright and Mypy. No Python source, checking configuration or
original evaluator was changed in this slice.

The [evidence manifest](../evidence/capability-context-2026-11-24.json) records
current source identities, exact commands, outcomes and the preserved negative
evidence. The full [item-evidence goal](requirements.md) remains open: approved
runtime-skill selection, authenticated session custody, actual human browser
handoff/resume, optional authorized notifications, independent recognition and
real CEO inventory execution still require work. No real-model research task is
claimed from these checks.

The Cargo/frontend/Git boundaries and the existing `npm run company` launcher
are preserved. This adds no dependency, model pool, registry, executor, DI
container, database migration or implicit cloud fallback. The incumbent company
process remains on its older sealed bundle; disposable checks do not update it.
