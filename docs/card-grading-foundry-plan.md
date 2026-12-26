# Card grading with overall PSA labels and Azure custom vision

Decision record: December 14, 2026. The owner has moved on from source recovery and asks us to proceed assuming approximately 10,000 cards with front/back photos and their overall PSA grade. Training photos are mostly slabbed cards; production inputs will be raw cards. The full monorepo objective remains in effect. This is a proposed model/API plan, not a trained model or deployed endpoint.

Current owner steering accepts an overall-grade fallback if the missing scores cannot be recovered. The [local MVP plan](card-grading-local-mvp-plan.md) records that selected path, the actual separated dataset counts and the next local importer slice. The earlier recovery-first clarification below is historical; no paid Foundry deployment is implied by the fallback.

Subsequent owner clarification restores **recovery of the existing reviewed annotations for a local model** as the immediate priority. The owner used the local VCV annotator. The overall-label-only route below remains a possible fallback proposal, not an accepted replacement for recovering the category labels. The current search traced the local score JSON, verified the two-card saved sample and the screenshot's separate 24-card crop package, and preserved partial browser geometry. The full reviewed cohort is still missing; no new training or cloud deployment is authorized by this clarification.

## Recommended path

Use a compact paired-image vision model with an ordered overall-grade predictor, image-quality checks and a separately fitted calibration artifact. Use Azure Machine Learning custom training and an online endpoint when cloud deployment is justified; Foundry can be the Azure project/experiment entry point where the selected project supports the backing workspace. Preserve a portable inference package for local evaluation and the original local-serving goal. A custom PyTorch model is not automatically a serverless Foundry Models deployment.

Foundry's managed Azure OpenAI vision fine-tuning currently supports GPT-4o `2024-08-06` and GPT-4.1 `2025-04-14`, but Microsoft documents exclusion of images containing people or faces. Player portraits create a material risk of skipped sports-card examples. Accepted-example counts would need verification in any separately authorized pilot. This is not the recommended primary training path for this corpus. [Microsoft vision fine-tuning documentation](https://learn.microsoft.com/en-us/azure/foundry/openai/how-to/fine-tuning-vision).

Azure ML supports custom model/scoring-script deployments and key-authenticated online endpoints. Online deployment compute incurs running costs and does not scale to zero; training clusters can use a zero minimum node count. Select CPU or GPU serving after measuring the full model, not from website visitor counts. Exact region availability, compute quota, runtime cost and production throughput have not been checked. [Endpoint capabilities](https://learn.microsoft.com/en-us/azure/machine-learning/concept-endpoints?view=azureml-api-2), [online deployment](https://learn.microsoft.com/en-us/azure/machine-learning/how-to-deploy-existing-model), [cost controls](https://learn.microsoft.com/en-us/azure/machine-learning/how-to-manage-optimize-cost).

## What the labels support

Ten thousand overall labels support a transfer-learning experiment for predicting the overall outcome. They do not identify the true per-corner, per-edge, surface or centering grades. Many different defect combinations can produce the same overall grade. Do not create numeric category targets by copying the overall grade, invert a guessed formula, or treat model-generated labels as independent human review.

The first candidate should train only an overall head. Measure centering ratios independently where the design permits a reliable border measurement; report an unavailable result for unsupported designs or poor geometry. Add corner, edge and surface heads when separately reviewed targets exist. A proposed annotation pilot of 300–500 deliberately varied cards would test rubric agreement and learning curves; that count is a planning starting point, not a sufficiency or accuracy claim. Grade the same card independently with a second reviewer on a subset before treating those labels as reliable.

Call numeric category outputs **estimated condition scores**, with an explicit basis and validation status. These are not official PSA subgrades. PSA publishes condition standards and defect notes; the model's aggregation function must remain our versioned approximation. [PSA standards](https://www.psacard.com/gradingstandards), [PSA defect notes](https://www.psacard.com/articles/articleview/11063/grader-notes-for-greater-clarity).

Do not take a simple mean of category scores and call it PSA's formula. Initially learn the overall distribution directly from the overall labels. Later compare a learned aggregator using validated category scores, measured geometry and image features against that baseline. Its coefficients, any severe-defect rules and the valid output-grade set must be frozen and evaluated before release. Preserve existing raw-estimate/final-grade distinctions; do not introduce an unsupported numeric grade such as 9.5.

## Dataset and raw-card validation

1. Build a provenance manifest with immutable front/back hashes, physical-card/certification identity, overall grade, grade provenance, year, set, sport/non-sport category, finish and capture source when available. Missing metadata stays unknown. Preserve source rights and scoped development authorization; a private training permission is not public redistribution permission.
2. Detect and rectify the actual card, retain its corners and edges, and remove slab labels, certification numbers, barcodes, backgrounds and filenames that reveal the target. Verify crops before feature extraction. Holder glare and reflections remain a source of mismatch even after cropping. Do not use generative enhancement to synthesize or remove apparent defects.
3. Deduplicate exact images, near-duplicates and repeated physical cards before splitting. All sides/crops/captures of one physical card stay in the same split. Check generalization by capture source/camera and unseen sets in addition to random grouped splits.
4. As an initial allocation, use approximately 70% training, 10% model/threshold development, 10% calibration and 10% locked testing, stratified where group constraints allow. This is a proposal; inspect the actual grade/category counts before freezing it. Crops do not multiply the number of independent cards. Never tune to the locked test set.
5. Obtain an independent cohort of raw-card photos linked to subsequent PSA results, including ordinary phone captures, before making raw-card calibration or accuracy claims. These physical cards must be absent from training/development. Use distinct raw-card calibration and final-test groups. A slab-only holdout measures slab-image performance and cannot establish raw-photo reliability.

Year, set, card stock/finish and sport/non-sport can inform the model only if grouped evaluation shows an improvement over image-only baselines. Use a shared model first. Report category-specific performance and calibration when there is enough independent evidence; sparse groups inherit a labeled pooled estimate or return insufficient evidence. Do not invent a separate confidence percentage or grading adjustment for every year/sport.

## Baseline and confidence

Start with the existing pinned compact DINOv2-small feature path in the separate specialist worktree. Compare its current regularized regression baseline with a small ordered-classification head on the same frozen splits. Only consider partial encoder fine-tuning or a larger encoder when the development results justify it. Local feature-extraction timing is not endpoint latency or grading accuracy.

The output should distinguish:

- The most likely supported PSA-equivalent outcome.
- Calibrated probability of that exact outcome.
- Calibrated probability of falling within one numeric grade point of the estimate.
- A calibrated prediction set/range, with nominal coverage and evaluation scope.
- Capture quality, unsupported-category status and abstention reasons.

Fit probability calibration on an independent calibration partition; temperature scaling is one baseline for classifier logits. Evaluate reliability, Brier/log loss and exact/within-one accuracy. A model's stated confidence, a geometric quality score, softmax output alone or agreement between generated answers is not validated correctness probability. [Calibration reference](https://proceedings.mlr.press/v70/guo17a.html).

Conformal prediction is an optional method for constructing prediction sets using held-out calibration data. Its usual marginal coverage depends on exchangeability with future inputs; it does not guarantee coverage for each individual card, each rare subgroup or a shift from slab scans to raw phone photos. Report empirical coverage and set width on untouched target-domain data. [Conformal prediction reference](https://arxiv.org/abs/2107.07511).

Reject blurry, cropped, severely reflective or otherwise inadequate captures before scoring; return actionable recapture instructions. A surface that cannot be inspected from the supplied photos remains unassessable. Return null for unsupported scores or unavailable calibrated probabilities. Detecting alteration/authenticity is a separate capability and is not established by predicting numeric grades.

## API and deployment boundary

Proposed request path:

```mermaid
flowchart LR
    Phone[User uploads front and back] --> Client[Client backend / user authentication]
    Client --> API[Grading API / client key / quota]
    API --> Capture[Decode / quality / rectify / crop]
    Capture --> Vision[Versioned paired-image vision model]
    Vision --> Result[Calibration / validated aggregation / JSON]
    Result --> Client
```

Preserve the existing specialist API contract where possible: `POST /v1/grades`, `X-API-Key`, `images.front`, `images.back`, `cornersResponse`, `edgesResponse`, `surfaceResponse`, `centeringResponse`, and `gradeDebug.rawEstimate` / `finalGrade`. Era/category metadata and calibration fields would be explicit versioned additions; the current strict request parser does not accept arbitrary new fields. This diagram describes proposed deployment, not current main-checkout routing.

Keep the long-lived client key on the client's backend. Public browser/mobile clients use short-lived user/session-bound upload authorization, not the shared service key. Keep the model endpoint's Azure credential on our server, preferably use workload identity where supported, and keep public client credentials separate from the private company/harness owner credentials. A grading client must not gain access to company controls or training storage.

Reuse the existing bounded upload, tenant isolation, private persistence, deadlines, idempotency and exact completed-result replay design. If metadata begins affecting predictions, bind validated metadata, preprocessing/model/calibration/aggregation versions and tenant identity into cache and idempotency semantics as appropriate. Preserve original-image hashes. Semantic caching must not substitute results between visually similar cards. Any new cloud worker adapter must be explicit, budgeted and confined to grading; no silent paid fallback.

Retain model version, calibration version, source cohort, timings and measured compute/token usage with each result. Run scoring and aggregation deterministically without a CEO/multi-agent workflow per image pair. The CEO may help offline development; runtime policy and deterministic accounting retain authority. Keep a bounded queue, per-client limits, cancellation and a terminal receipt for interrupted work. Capacity planning uses actual scans/minute and peak concurrency, not one million website visits.

## Existing work and smallest next slice

Read-only inspection found the specialist implementation in the separate worktree `/Users/rmonzingo/.codex/worktrees/local-card-grader/gents-rust-lab`, not in this checkout:

- `crates/harness/src/bin/card-grader.rs` and `src/card_grading/{mod,worker,tests}.rs`.
- `config/schemas/card-grading.openapi.json`, development version 0.2.0.
- `service/card_grading/{images,encoder,heads,train,export_features,runtime,evaluate}.py`.
- `docs/185-local-card-grading.md` and `docs/186-card-grading-local-model-evidence.md`.

The existing heads support missing region targets and a separate overall head; confidence is explicitly uncalibrated. The current real-data export path depends on reviewed annotation input. This is software preparation, not a qualified grading model, a published client API, or evidence that this main checkout contains those changes. Preserve the separate worktree's uncommitted source and original evaluator; do not silently merge it or add another service/crate.

The next bounded implementation slice is an **overall-label-only dataset/export adapter** in the specialist source, with exact paired-image/physical-card provenance and all unavailable region labels left null. Preserve reviewed-annotation import alongside it. Verify duplicate/split isolation, target leakage removal and missing-label behavior before training. A later explicit reconciliation can integrate reviewed specialist changes into this monorepo without changing Cargo boundaries or the current default company/model.

Then train one local baseline, evaluate on frozen splits, establish a separate raw-photo calibration/test cohort, and add category labels/calibration in measured increments. Prepare the Azure custom model, scoring-script and environment definitions locally after the portable worker passes. Cloud training/deployment must have an explicit maximum spend, maximum compute duration/instances and cleanup owner before execution. Cost alerts alone are not a hard spending limit.

Verification before public release must cover: exact/within-one grade accuracy with sample counts and uncertainty; grade/category confusion and calibration; raw-photo abstention and failure rates; category-score accuracy only against reviewed category labels; end-to-end p50/p95 latency, sustained peak request load, resident/GPU memory, cache effectiveness and actual cost per successful grade. Quality thresholds must be chosen before final testing; none are silently relaxed to obtain a passing report.

## Checks performed for this decision

Inspected current Git state, architecture boundaries, the separate specialist API/schema/model sources, and the linked current Microsoft/PSA/calibration documentation. The user confirmed the slab-training/raw-production mismatch. No new dataset download, encoder/model invocation, training, Azure provisioning or endpoint invocation was performed. This change adds documentation only; no existing evaluator, grant, model default or runtime was changed.

The Microsoft Foundry skill's mandatory local prerequisite check installed `microsoft.foundry` 1.0.0-beta.2, its listed `azure.ai.*` dependencies, and `azure.ai.evaluations` 1.0.0-beta.2 under the existing azd 1.34.2. The latest Foundry extension required a newer azd, so the installer selected its compatible version; azd itself was not upgraded. This was local tooling setup, not cloud resource creation or a deployment-readiness result. Actual grading accuracy, calibration, production memory/latency, cloud quota and cost remain unknown.
