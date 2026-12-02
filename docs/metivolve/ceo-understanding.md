# CEO requirement analysis in the existing planning service

The new experimental planning protocol reuses the existing quarantined MCP
intake proposal, CEO model policy, runtime pool, owner source lookup and planning
journal. It adds no executor, service container, model registry or grant system.
A requirement assessment is advisory and is never a plan, confirmed owner fact,
verified answer or permission to execute. The broader platform remains incomplete.

## Entry and compatibility

The existing command remains `npm run company`. Enter tasks under **Plan with
the CEO** at the URL printed by the launcher, normally
`http://127.0.0.1:8788/?autoconnect=1`. The launch terminal streams retained event
metadata; the authenticated conversation retains private questions and results.
The experimental initial-planning option remains unchecked by default.

A compatible server advertises `planning_intake_version: 2`. The building uses
that version for a new experimental conversation and preserves each saved
conversation's retained version. A version-2 conversation cannot silently
continue against a server supporting only version 1. Ordinary conversations and
version-1 admissions retain their previous wire protocol and behavior.

The authenticated planning endpoint accepts:

```json
{
  "op": "plan",
  "version": 2,
  "turn": {
    "message": "The original task and available context",
    "expected_revision": 0,
    "initial_planning": "adaptive"
  }
}
```

The path remains `/api/companies/{company}/planning/{planning-id}`. Version 2
requires adaptive initial planning. Follow-up actual owner input retains version
2 and uses the current revision; it omits the immutable `initial_planning` field.
No model, staffing, workflow or repair prompt is required from the owner.

## Analysis, planning and authority

Eligible exact/source-cache answers still run before model admission. On a miss,
the existing policy chooses the local CEO model. The new phase admits one
1,024-token analysis call. Its packet retains the exact normalized task input,
all owner context slots, actual clarifications and scoped retrieved evidence.
Source manifests and descriptors identify retained inputs; they do not disclose
raw native arguments or imply contents, availability or permission. Repair
messages do not become owner requirements. Reasoning-only mode does not search
the source corpus.

The shared proposal distinguishes intent ambiguity from `input_readiness`:

- `sufficient`: the model proposes that necessary inputs are present.
- `discover`: the model proposes investigating an identified target.
- `needs_owner`: essential input is missing; required inputs and specific owner
  questions must both be nonempty.

These are untrusted classifications. Every enum combination and question
invariant is checked by the version-specific host contract. Version-1 validation
rejects the new fields; a model cannot opt a legacy caller into another contract.
Native receipts must still bind to the exact packet and retain native process,
stop, token and zero-provider-charge evidence. Invalid text is withheld while
safe failure categories, hashes and receipts remain inspectable. Questions must
also fit the existing UTF-8 owner-question transport before protocol acceptance.

Validated essential questions become a labeled host projection with no workers,
criteria or native tools. A clear assessment instead joins the ordinary planning
packet as advice. Full planning still receives the real capabilities and uses
the existing CEO selection, distinct-weight independent review and at most two
strategic repairs. Source lookup runs again after analysis to recheck freshness
and access; the earlier snapshot is not reused as current permission.

## Durability and resource limits

Version-1 admissions remain unchanged. Version 2 explicitly freezes one analysis
call, its reply limit and a maximum of thirteen native requests for the initial
plan and two reviewed repairs, versus the older implicit twelve. It does not
renew the existing nine-turn conversation allowance. Configuration, model policy,
original owner contract and admission identity remain bound to the journal.

Requested/completed analysis events carry a host call ID. Terminal projection
prints correlation, timing and usage metadata rather than private proposal text.
Reading the current revision does not relabel an older analysis from a previous
revision as current; earlier receipts remain in the retained audit.

When the retained owner request explicitly forbids tools (for example, a
literal `no other ... tools` list), the host narrows the response schema and
catalog to an exact empty `tools` array and an empty native source/artifact
graph, then rechecks the boundary after decoding. The check accepts both the
full retained task request and its compact prompt representation, so a model
cannot bypass the owner fence by moving an operation into `native_contracts`.
This does not infer a workflow or rewrite a model reply: a violating reply is
rejected. Ordinary mentions of tools remain unrestricted, and an explicit
owner `tool_ceiling` retains its existing behavior.

The existing `resume_planning`, `stop_planning` and owner abandon operations remain
authoritative. A partial or ambiguous native turn requires inspection and is
never automatically replayed. Owner abandonment invalidates the pending revision
before a later inference phase can be admitted. Stop and shutdown are checked
between phases; this does not promise immediate interruption of an in-flight
native call. Accepted model questions do not approve execution or complete work.

## Qualification and remaining work

The older November 28 missing-input trial remains retained as historical
negative evidence: it used the earlier readiness profile and continued into
planning. A source-matched rerun of the compact v2 missing-input case now
passes. The local CEO returned `awaiting_owner_input` with the exact question
`What is the content of the report that needs to be summarized?`, retained one
validated understanding call, did not dispatch full planning, and left the
canonical store unchanged across repeat, resume and restart probes. It took
15.95 seconds and reported $0 provider fees. See the
[source-matched missing-input report](../data/ceo-understanding-checks/3a89e93a-5ebe-40f5-92e7-c7a4abe78cef/native-requirements-missing-current/report.json).

The fresh frozen clear-case trial now passes against the unchanged literal
three-fact oracle. It used the actual v2 requirements-only analysis, ordinary
planning, independent review, output judging and a bounded worker run. The CEO
selected one local PM stage with `tools: []`, the candidate preserved all three
supplied facts, the control status remained `ready_for_owner_review`, every
replay/resume/restart check was unchanged, and reported provider fees were $0.
The isolated run took 140.1 seconds and did not authorize work at the root
request; execution was admitted only through the trial's existing owner gates.
See the [portable verification record](../evidence/ceo-understanding-2026-11-30.json)
for exact checks and limits. Synthetic host tests remain supplemental, not task
acceptance.

General input sufficiency, local model/prompt qualification, fit-aware recovery,
in-flight crash recovery and all platform scenarios remain open. The shared
controlled schema validator does not implement arbitrary JSON Schema: these new
cross-field alternatives use its supported constant branches. Existing uses of
`enum` need a separate compatibility and enforcement audit; this slice does not
change global tool validation. No acceptance rule, owner criterion, model pin,
context limit, configuration grant or independent judge is weakened.

The incumbent older sealed harness is preserved. Source/build checks do not prove
that the newly compiled Rust binary is active at its normal URL. Isolated trials
use separately owned harness/model ports and disposable companies; they do not
restart or mutate the incumbent company.
