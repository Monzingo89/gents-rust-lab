# Artifact references in ordered-stage handoffs

November 25, 2026. The full [item-research requirements](requirements.md) and
original independent acceptance remain intact.

Accepted CEO stages previously replaced every native result over 2,048 bytes
with an omission marker. A genuine public capture is larger than that threshold,
so its capture ID and source path/hash disappeared from the next stage's
structured `native_results`, even after the journal retention repair.

The existing worker-packet formatter now produces the handoff view. Small values
remain exact. An omitted value can carry a separate `artifact_reference` with
the source actor, confined path/hash, optional byte count and original result
hash. Native page/frame/caption/download results can also retain their capture
ID, source tool and kind. Only matching successful worker receipts with valid
artifact paths/hashes qualify for this projection. The locator is bounded to
2,048 bytes and excludes page text, model claims and arbitrary nested metadata.

The original receipt stays unchanged and covers the **full retained result**,
not the locator or omission marker. Matching local hashes do not establish a
canonical receipt by themselves. The locator is historical context, not current
authority; existing native consumers recheck current sharing, epoch, receipt and
source bytes. The [capture-reference crop API](capture-references.md) performs
those checks before computation and again before publication.

Current handoff authorization, frozen actor/stage identity, policy revision,
six-result window, grants, budgets, journals, independent stage acceptance and
complete final review remain with their existing owners. No new service,
factory, registry, dependency, model selection or workflow was added.

The regression first reproduced the missing capture ID, then passed through
both the journal formatter and accepted-stage view. A second test rejects
inconsistent actor/tool/phase/status/epoch/hash fields, unsafe paths and oversized
locators, excludes an unrelated source-tool ID, and preserves small values and
original receipts. All eleven worker-packet tests, 477 harness tests (27 opt-in
cases ignored), strict workspace Clippy, formatting, affected native denials and
the eleven-check offline baseline passed. The broader smoke and exact source/log
hashes are recorded in [the evidence](../evidence/handoff-references-2026-11-25.json).

The existing autonomy smoke also passed, including persistent questions, restart
recovery, admin veto and uncertain-effect handling. Its model decisions are
simulated. A fresh first-party Python run passed all fifteen checks across 176
files: Ruff, formatting, Pyright and all existing mypy environment groups. No
Python source, checking configuration or diagnostic suppression changed here.

These are formatter/control-plane checks. No fresh CEO task, model qualification
or item-finding result is claimed. Next, add generic spatial observations tied
to the captured pixels, then use retained real execution failures through normal
CEO repair and architecture/owner gates. The CEO continues choosing staffing,
models and workflow under owner policy; the full video, owner-access, human
challenge, optional notification and thousand-row requirements remain open.
