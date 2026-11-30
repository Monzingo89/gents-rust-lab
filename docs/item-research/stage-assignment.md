# Current CEO assignment in the building dossier

November 25, 2026. The original [requirements](requirements.md), CEO ownership,
runtime policy and independent acceptance remain intact.

The [actual revision-9 trial](../evidence/actor-model-context-2026-11-25.json)
showed live inference/tool activity while the Gent dossier labeled configured
role duties as “Current assignment.” The profile only understood the legacy
`route_accepted` event. Ordered CEO jobs already retain their assignments in
`jobs[].intake.ceo_plan.assignments`; scoped worker/tool events and accepted
stage handoffs already identify execution progress.

One read-only projection in the existing `task-activity.js` now derives the
current actor/task from those saved assignments and matching company/run events.
It assumes no initial work before dispatch, checks accepted handoffs against the
saved assignment, tolerates repeated handoffs and truncated history, and declines
ambiguous or malformed plans. Foreign, disconnected, inactive and terminal views
cannot label a task current. This changes presentation only: it starts no model
or tool, grants no permission, accepts no task and changes no animation state.

The existing profile uses the projected task for its current actor. Configured
duties are labeled “Role responsibilities”; stopped legacy routes retain their
text under “Previous assignment.” Existing HTML escaping renders task text
inertly. Signal updates also refresh an open dossier so connection loss clears
the current-task label promptly.

The actual profile-source regression fails before and passes after the change.
Seven new tests are appended without changing original test bytes. All 29 screen
tests, nine Rust office-activity cases, three usage cases, four native progress
cases, syntax, UI build and all eleven offline integrations pass. The Rust and
178 first-party Python sources remain unchanged from the preceding strict
Clippy/rustfmt/503-test and fifteen-check Python results.

A separate actual-browser DOM fixture uses explicitly simulated saved plans and
host events. It verifies initial dispatch, actor/task handoff, inert untrusted
text, disconnection/reconnection and cancellation. It makes no model call or task
mutation. The first attempt failed because the bundled Playwright browser was
absent; that failure is retained. The installed Chrome passed without downloads.
Both owned static-server groups were stopped. Screenshots were inspected.

[Source-bound evidence](../evidence/stage-assignment-2026-11-25.json) retains the
checks, fixtures, screenshots and custody. This UI repair does not resolve the
real trial's wrong batch-creator proposals or qualify item matching, animation,
video or complete task execution. Continue the native namespace diagnostic and
the entire original inventory/video/matching/approved-human/session checklist.
