# Owner tool ceilings for CEO plans

This slice closes two planning admission gaps on the path to the complete
[item-research goal](requirements.md). It does not qualify a successful research
job, authenticated browser access or independent item recognition.

## Scope and existing owners

The owner may supply `planning_constraints.tool_ceiling`, a bounded array of
unique registered capabilities. A whole tool permits its registered operations;
an operation permits only itself. An explicit empty array permits no proposed
tools. Omitting this field preserves existing conversations. Once supplied, the
constraint is immutable within that conversation; later omission retains it.
Starting a new conversation is the existing way to change planning constraints.

The CEO still chooses actors, tasks, stage order, tool subsets and local models.
No call, job, grant, model selection or fixed workflow is created by the ceiling.
The native decoder, prompt capability/catalog view, post-compilation validation,
job intake and policy installation enforce the same ceiling. Automatically
compiled readback permissions do not bypass owner limits. The existing host
`finish` control remains distinct from tool I/O permission.

New ready plans assigning `item_batch:record` or `item_batch:release` must give
that same actor claim capability. A token from another actor cannot transfer
claim ownership. This mirrors the existing native checkpoint contract; it does
not change old frozen jobs or prescribe an inventory workflow.

The existing CEO form adds optional **Tool limits**. It restores saved limits,
clears stale selections when switching to an unrestricted conversation, and
resets controls for a new conversation or connection. An older harness does not advertise the
new control. Execution still uses the existing frozen review and owner approval.

Implementation stays in `ceo_planning`, `ceo_team`, `planning_catalog`, existing
company intake/config and the current frontend. No new crate, dependency,
registry, executor, model pool or DI container is introduced. No DB schema,
approval, grant or existing job is migrated.

## Evidence and limits

The [evidence manifest](../evidence/ceo-tool-scope-2026-11-24.json) retains the
before/after checks, live read-only browser evidence and negative real-model
trial. Both new planning regressions failed before the implementation and passed
afterward. Existing evaluator assertions and the full goal remain intact.

The actual browser used a real isolated harness with explicitly synthetic saved
conversations. It performed no model request, task approval, policy install or
external action. Three observer failures remain retained: two attempted to fill
the initially hidden company input, and one opened the floor before the async
connection completed. The corrected observer sets only the fixture's input value
before connecting, waits for actual connected state, checks the real saved-session
API and retains every original scope/reset assertion. No API response is mocked.

One fresh real CEO trial retained the original public-source request, exact
acceptance strings, CSV bytes, private oracle, attempt ceilings and worker budget.
Its new explicit owner ceiling narrows the same requested public-research scope.
No prior failed trial was changed. All ten original driver assertions are unchanged.

The configured policy selected Qwen3-8B. Its first plan contained every requested
tool family, same-actor claims and records, and no generic workspace mutation.
This is structural planning evidence only. The proposed task order still needs
independent review; it is not proof that evidence would reach the exported row.
The later architecture assessment failed output-classification validation. The
rejected response remains withheld with its hash and measured usage. The original
gate was retained, with no override, automatic retry, approval or research job.
Three actual local call receipts report zero provider inference fees; hardware,
electricity, GPU memory and development cost are not qualified. Planning reported
3,274 input tokens, 679 output tokens and 16,601 ms reply latency for this one case;
no speed or quality comparison to previous differing trials is claimed.

Fresh verification passed 455 harness tests (26 opt-in cases ignored), 46 affected
native governance/queue/workspace/replanning tests, 12 focused Node tests, strict
workspace/all-target Clippy, rustfmt and the frontend production build. All eleven
existing offline baseline checks passed with zero generative calls, including 22
screen projection tests. All 176 first-party Python files again passed Ruff,
formatting, Pyright and Mypy under the unchanged checking configuration. The
browser fixture initially reused the unit-test log filename; the harness suite
was rerun successfully into a separate retained transcript. No source change or
test weakening was used for that rerun. A full workspace/platform pass is not
claimed; the preceding broad-suite startup timeout remains retained.

The ordinary startup remains `npm run company`. Enter tasks in **Plan with the
CEO** at <http://127.0.0.1:8788/?autoconnect=1>; live execution logs use the launch
terminal and building UI. The incumbent process was preserved and still uses an
older sealed bundle, so it does not yet expose these source changes.

Remaining work includes the failed output-classification protocol, distinguishing
captured/retrieved media from generative-media requirements, exposing necessary
existing broker research/notification controls to CEO planning, governed runtime
skill assignment, owner session custody, actual CAPTCHA/2FA resume, real YouTube
matching and independent image accuracy. CSV/XLSX infrastructure and a source-bound
ASR probe cannot establish a thousand-row company workload or complete this goal.
