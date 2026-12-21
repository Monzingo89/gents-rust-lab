# Local Office and its disconnected Preview

The source branch changes the local office; its preview is a separate Vite
artifact. Never publish the local harness, MCP tool port, model weights, run
database, cloud credentials, or subscriptions. The hosted preview disables
connections and applies a network-denying CSP. The existing Metivolve
introduction and support endpoint are separate.

## Running on the Mac

Run the existing company start command from a clean configured checkout,
separately from any uncommitted work. For phone access on your own network, use
the existing \`npm run company:mobile\` pairing flow rather than an internet
tunnel. The normal setup leaves the port on loopback; never use a public bind
to get around pairing. See [the local task routes](local-task-routing.md) for
review boundaries, cache, and opt-in idle research. Live operations use
observable status, receipts, and rubric outcomes, not model chain-of-thought.

## Optional Azure and subscription figures

The owner can refresh aggregate figures using an already authenticated Azure CLI
identity and an explicit subscription. This is a read-only collection. It does
not deploy a model, enable a service, install extensions, or create resources.
An existing cost-reader permission, resource-reader permission, and optional
Application Insights read permission are separate. The collector keeps only
aggregate numbers and their refresh times. A failed refresh leaves the last
observation intact, flagged stale after 26 hours.

    python3 scripts/refresh-observatory.py --subscription <subscription-uuid>
    python3 scripts/refresh-observatory.py --subscription <subscription-uuid> --app-insights-resource-id <resource-id>
    python3 scripts/refresh-observatory.py --monthly-subscriptions-usd 12.99

App Insights figures are counts, not log records. The Foundry/ML and analytics
figures are inventory summaries, not evidence of workspace connectivity,
model training, or cloud inference. Unknown figures stay unknown; the manual
monthly amount does not read bank or billing accounts.

References: [Cost Management Query](https://learn.microsoft.com/en-us/rest/api/cost-management/query/usage?view=rest-cost-management-2025-03-01),
[Azure Resource CLI](https://learn.microsoft.com/en-us/cli/azure/resource#az-resource-list),
[Azure Application Insights CLI](https://learn.microsoft.com/en-us/cli/azure/monitor/app-insights#az-monitor-app-insights-query).

## Release checks

    npm ci
    npm run office:preview:build
    python3 -m unittest discover -s scripts -p test_office_observatory.py

The preview uploader may publish only the contents of
\`site/office-preview-dist/\`, after GitHub verifies the same commit and
dependency checks pass. Use a Preview deployment, not \`--prod\`. Published
contents include the source revision, no API functions, and no models or
credentials. Reverting the feature branch or leaving the existing production
deployment in place does not affect local data.

The desktop Rust lock includes an inactive optional Chrono entry. The audit
verifies its absence from the resolved cross-target graph before excluding the
specific unmaintained notice. This does not suppress any Chrono vulnerabilities
or loosen the existing hash-verified GLib security backport checks.
