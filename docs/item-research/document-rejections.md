# Controlled CSV-sheet rejection diagnostics

November 25, 2026. The full [requirements](requirements.md), original evaluators,
CEO responsibility, local-only policy and monorepo boundaries remain intact.

The retained [real trial](../evidence/batch-namespace-2026-11-25.json) made a valid
CSV read, then supplied a worksheet selector for that same pinned CSV. Python
correctly rejected it, but both worker and host replaced the cause with generic
errors. This is a diagnostic gap, not permission to accept an invalid request.

The existing rejection now raises a `ValueError` subclass. The existing catch
adds only its fixed `csv_sheet_selector` code; the old generic error field stays
unchanged. It never serializes exception text, row contents, selector values or
tracebacks. Other validation/library failures retain the old generic response.
The native host recognizes this code only from its pinned table worker and only
with an explicit failed response. It returns a fixed CSV/omit-sheet explanation.
Foreign worker codes and arbitrary child messages remain generic. No validation
is duplicated or relaxed, and no request argument is stripped or corrected.

The existing script-byte check, isolation profile, cleared child environment,
process/byte/CPU limits, descriptor-relative I/O, source pins, audit and publication
boundaries remain unchanged. No new service, factory, dependency, model, policy,
grant, public success schema or workspace migration is introduced. Existing
callers catching `ValueError` remain compatible.

Two Python wire cases, one actual native CSV failure/valid read and one native
foreign-worker privacy case cover the change. The reason cases fail before and
pass after; original test bodies are byte-identical. All sixteen Python document
cases, three native table cases, 115 library cases, 503 harness cases, 22 inventory
cases, nine image cases and 46 permission/intake/queue/file cases pass. Ruff safe
fixes explicitly disable unsafe fixes, and Ruff formatting covers all 178 normal
first-party Python files. A fresh fifteen-check report passes, including Pyright
and Mypy with unannotated bodies checked. Checking configuration is unchanged.
All 46 integration targets pass bounded strict Clippy groups, followed by the
original strict all-target workspace command and rustfmt. All eleven offline integration commands pass.

The initial unchanged 180-second permission command timed out after eleven
governed cases passed and before intake emitted a test banner. No diagnostic or
cleanup failure was emitted; the exact startup/compilation cause remains unknown.
The same command passed on retry within the original limit. Both are retained.

[Source-bound evidence](../evidence/document-rejections-2026-11-25.json) retains
red/green checks, source custody and the fresh Python report. This slice makes no
model call and establishes no improved model comprehension or real task success.
The prior actual task still failed its unchanged oracle and exported no row.

Read-only source/checkpoint inspection found a separate construction difference:
ordinary workers receive the existing `accepted_prior_stages` projection;
executive recovery authorizes those handoffs but omits that projection, then
removes its progress index. Its five-result window in the retained cancelled run
contains table reads, capture, crop and vision, excluding batch creation while
accepted handoffs retain the original batch creator. This is not a reconstruction
of the exact admitted model input or an explanation of all ordinary failures.
Next, prove and consolidate the existing handoff construction after current
handoff authorization. Reuse the existing field/projection and common constructor;
avoid a new input channel, argument correction or grant. Continue the full
inventory/video/matching/approved-human/session goal and preserve the incumbent.
