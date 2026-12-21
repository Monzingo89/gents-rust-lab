# Local task routing and evidence

The local company API accepts `POST /api/local/tasks` with `prompt` and optional
`definition_of_done` (up to eight lines). It requires a loopback local-company
runtime, or the existing paired mobile proxy, and is never a cloud-model entry
point. Check `/api/config.local_task_router` before using it.

- **Direct:** a short, knowledge-only request with no completion criteria or
  signs it needs tools. The runtime chooses an installed owned GGUF that fits a
  conservative estimate of available RAM. The exact answer can be reused for
  ten minutes in the local process. The API keeps at most 24 ephemeral jobs
  and never writes quick prompts or replies to the company journal.
- **Reviewed:** uncertain, action-oriented, explicit criteria, or insufficient
  resources for the requested route. Use the existing local CEO planning,
  native action authorization, independent acceptance, and checkpoint/retry
  flow. Routing does not approve work, fetch weights, or change permissions.
- **Research:** recommends multiple perspectives for larger evaluation requests
  when observed free memory is at least 8 GiB. The response is
  `requires_plan`, not proof of deployment or concurrency. The CEO still
  prepares the execution plan; the native runtime controls actual concurrency
  and may serialize calls. The optional existing small-model lane setting is
  still resource-gated. Without enough observed memory, favor reviewed
  sequential planning.

Quick jobs can be polled at `GET /api/local/tasks/:id` and stopped at
`POST /api/local/tasks/:id/cancel`. The API sends a concise activity summary,
not private reasoning or partial model output. No weight downloads are started
automatically. New model downloads should use the existing owner-controlled
provenance and capacity checks.

The completion event carries a `criteria_score_percent` when the independent
judge returns valid evidence for the frozen criterion keys. The score is the
fraction of those criteria assessed as passing, not a confidence estimate.
93% is a floor, but every existing mandatory check and artifact gate still has
to pass, and the judge must explicitly accept. Malformed evaluations are
unscored and retried separately from failed checks.

Set `GENTS_IDLE_RESEARCH=1` in the local company environment to opt into the
existing bounded notebook with a rotating topic. It can sample once every
three hours while the office process is running, for at most two minutes per
cycle, with at least 5 GiB free, yielding to foreground work and training.
It reviews aggregate local evidence only, records one hypothesis (not a
verified improvement), and never downloads models, edits the repo, starts
training, or spends tokens on hosted providers. It is not an unattended
deployment or automatic fine-tuning service.
