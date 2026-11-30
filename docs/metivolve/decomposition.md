# Declarative task decomposition

The existing registered task engine can now execute a bounded proposed task DAG
without adding a new checked-in recipe for every sequence of work packets.
This is partial progress toward the [full platform specification](requirements.md),
not completion of dynamic loops or autonomous CEO orchestration.

## What changed

Intake already returned typed subtask IDs, objectives and dependencies, but routing
kept only the objective strings as analysis. It selected a fixed recipe, and model
admission rebuilt that recipe a second time. Workers therefore received generic
stage instructions instead of the proposed work packets.

`WorkShape::Decomposition` now compiles two to eight topologically ordered work
packets into `decompose/v1`. The host namespaces work IDs and adds one finalizer
that consumes terminal work results. Independent ready nodes can execute together
under the existing scheduler; dependent nodes receive only their declared results.
Per-node objectives are separate packet data. The original normalized task,
constraints and proposed acceptance criteria remain present in every packet.

The host still owns the model registry, local pin admission, tools, validators,
source/access epochs, resource limits and lifecycle. A graph cannot install code,
permissions, models or a new executor. Its dependency frontiers must fit the
current fan-out policy, and its minimum calls/tokens must fit the current budget.
These are flat task graphs; existing hierarchy/depth policy remains distinct from
the number of sequential dependency steps. Conditional and recursive loops are
not supplied by this definition.

Admission now binds a feasible evaluated model onto the validated proposed plan
instead of rebuilding it and discarding the graph. Explicit existing fixed
recipes keep their original shape and instructions. They reject an injected node
objective. Configured recoverable-failure rules can still select their existing
fallback recipes, retaining original criteria and consumed resources.

The existing injected checkpoint store also persists node objectives and graph
receipts. Resuming a matching interrupted owner task skips its completed prefix;
changing an admitted objective invalidates the checkpoint binding. This does not
change actor-private native custody or add automatic replay. See
[the continuation contract](workflow-continuation.md).

## Entry points and compatibility

The launcher remains `npm run company`; the normal user interface remains
**Plan with the CEO**. This increment does not reroute that interface or replace
CEO model selection. The graph is consumed by existing registered owner/native
execution callers when their owner-configured evaluated intake is enabled.
The owner task endpoint accepts its existing `execute_workflow` operation with
free-text `input`; no graph, model, tool or permission hint is required from the
caller. Intake can continue selecting a simpler atomic or fixed recipe.

The public capability response describes the graph separately from fixed
templates. `target/debug/gents-local-mcp --task-schemas` regenerates the checked-in
schema from the Rust contracts. No schema comparison test was relaxed.

Old JSON node/stage packets omit the optional objective and serialize unchanged.
`intake::AtomicSubtask` retains its public re-export after moving the shared type
into domain contracts. Rust callers constructing `PlanNode` literals must add
`objective: None`; factory callers need no change. Exhaustive Rust/strict JSON
consumers must recognize the new `task_graph` coordination value before consuming
new decomposition plans. All first-party constructors are updated together.
No Cargo member, service, dependency, grant, model assignment or Git boundary was
changed. The older incumbent service was deliberately not upgraded during checks.

## Verification and limits

Model-free regressions exercise the actual coordinator, worker packets, parallel
roots, exact dependency handoffs, source/objective identity, budgets, fan-out,
validator/tool/locality denial and an authorized fallback after invalid output.
A persisted restart case retains objectives and consumes the completed prefix
within the original exact budget. Initial compile and new-fixture setup failures
are retained separately from the subsequent checks.

The opt-in `scripts/task_graph_live.py` diagnostic reuses `local_trial` and the
installed pinned model from the existing probe catalog. It freezes one explicit
topology diagnostic, its literal oracle, six-call/8,192-token/no-retry/no-replan
budget and 120-second task deadline before dispatch. It supplies no template hint;
intake proposes the graph. Its source is protected from model source patches.
This is a diagnostic of the registered path, not an arbitrary-objective CEO test
or production profile admission. A failure must remain a failure.

Three retained real-model trials failed the unchanged task/topology oracle:

| Candidate | Actual result |
| --- | --- |
| Installed Qwen3-4B, initial graph instruction | Correct literal answer through a single direct node; requested graph absent; 2 native calls |
| Same 4B, general explicit-execution instruction clarified | Still selected one node; its worker supplied a citation without retrieved evidence, which the existing validator rejected; 2 native calls |
| Installed Qwen3-8B, same clarified instruction | Selected atomic grounded generation and added an evidence requirement; the retrieval miss blocked dispatch of a worker; 1 native call |

No real model selected `decompose/v1` in these trials. All five actual native calls
reported zero provider fees; electricity/development cost and peak/GPU memory are
unknown. Each owned service group stopped cleanly. No task, acceptance check,
call/token/deadline ceiling or validator was relaxed after a failure. The CLI's
`--model qwen3-8b` comparison selects another already pinned local artifact; its
larger weight reservation remains subject to the host memory guard. The task and
acceptance-check AST are identical to the original frozen probe. These results
do not establish that a larger model is generally better or qualify either model
for this planning capability.

Deterministic tests establish graph execution, objectives, dependency handoffs and
recovery. Real-model graph production remains unqualified; a correct final string
cannot replace the requested execution evidence. The next gate is preserving and
independently validating execution requirements through the actual strategic
planner, then feeding structured failures into a governed revision loop. Repeating
the same unaccepted proposal or adding a task-specific routing shortcut is not
qualification.

For bounded owned-process supervision after an offline workspace build:

```sh
python3 - <<'PY'
import json, os, sys, uuid
from pathlib import Path
sys.path.insert(0, 'scripts')
from local_evaluate import run_check
folder = Path('data/local-evaluation') / ('task-graph-' + str(uuid.uuid4()))
folder.mkdir(parents=True, mode=0o700)
env = {k: v for k, v in os.environ.items()
       if k in {'PATH', 'HOME', 'USER', 'TMPDIR', 'LANG', 'SHELL'}}
result = run_check('task-graph', [sys.executable, 'scripts/task_graph_live.py'],
                   240, folder, env)
(folder / 'report.json').write_text(json.dumps(result, indent=2) + '\n')
print(folder / 'report.json')
raise SystemExit(0 if result['passed'] else 1)
PY
```

Exact current results, retained failures, source identity and measurements are in
[the evidence](../evidence/decomposition-2026-11-27.json). No result in this
increment proves conditional/nested/event-driven loops, model-driven graph
revision after failure, missing-tool provisioning, extended-duration policy,
real-model restart or the full scenarios A–J.
