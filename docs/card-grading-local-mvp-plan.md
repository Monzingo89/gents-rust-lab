# Local front/back grade estimator using recovered data

Decision: December 14, 2026. The owner delegates the fallback plan if the missing
human scores cannot be recovered. Proceed toward an **overall-grade estimator**
using the image pairs and reported overall grades we actually have. Missing
subgrades do not block designing that experiment. This document is a plan and
verified inventory, not a trained model or a running client endpoint.

December 15 implementation status: the separate specialist worktree now has the
overall-only admission/export path, shared source-image validation and bounded
one-candidate pilot. Its operator guide is `docs/card-grading-overall-import.md`
in `/Users/rmonzingo/.codex/worktrees/local-card-grader/gents-rust-lab`. The actual
corpus produced a 640-pair review queue; the supervised pilot recorded zero fits
because no source-bound image/identity reviews are admitted. The code is not
merged into this checkout. Missing region scores no longer block overall-only
import, and no real training or endpoint qualification is claimed.

## Verified starting point

The private datasets are organized at immutable `split-v1.0.0` releases:

- [Originals](https://huggingface.co/datasets/DonV1to/vcv-card-originals), commit
  `7d8ce7c291e531d98f8c34801cb604199b3db2e9`.
- [Regions](https://huggingface.co/datasets/DonV1to/vcv-card-regions), commit
  `c6fb8e68f38b9132c5223f380a7d001fe1ec7665`.

The saved pair manifest has 10,440 complete front/back pair records: 6,401 train,
1,017 validation, 953 calibration, 2,045 test and 24 review. These are candidate
groups, not proven unique physical cards. Two test groups have conflicting
reported grades and remain excluded until reconciled. There are 927 quarantined
assets outside default image loading. All pair records still declare
`training_eligible=false`; organization does not grant training eligibility.

The region dataset has 490 views of 27 parents, including 36 numeric region
scores for two parents and 454 unscored views for 25 parents. Crops of one card
do not create independent training examples. The existing scored sample spans
two low overall grades and cannot qualify general subgrade prediction.

The latest bounded recovery found 183 timestamped backup filenames in historical
editor tool output, including August 25 backups. Their file bodies are still
missing. It recovered no additional usable numeric labels. Earlier records
corroborate annotation activity on more than two cards; this result does not
establish that the user only annotated two cards or that every backup is lost.

Source records include `testUseOnly=true`, `trainingEligible=false`, historical
permission statements and `EBAY_PICTURE_ORDER_FRONT_THEN_BACK_REQUIRES_QA`.
Preserve them. The existing separate project authorization covers private local
development/testing, not public dataset/model redistribution or commercial
deployment. Bind that authorization and each admission decision in a derived
manifest; do not overwrite source flags. Public-release scope remains unresolved.

## Chosen implementation path

1. **Admit an overall-label cohort.** Read the pinned originals pair manifest
   and its exact parent record bodies. Verify reported numeric grades against
   their image/listing evidence using a stratified development sample, then
   quarantine contradictory, unreadable or ambiguous examples. Report these as
   source-reported grades until independently verified. Fully decode each
   admitted image; confirm front/back orientation and card boundaries. Mask or
   crop the slab label, grade, barcode and certification number while retaining
   the card's corners/edges. Filenames, listing text and certificate identifiers
   must never enter prediction features. No generative image repair.
2. **Freeze identity and splits.** Keep existing test membership, including the
   200 historically frozen test groups. Add perceptual/certification duplicate
   review so multiple listings/captures of one physical card stay together. If
   an alias crosses partitions, quarantine it or move development members out
   of training; never pull held-out examples into training. Review/calibration/
   test/quarantine data are never fitted as training examples. The current
   group/hash checks do not prove this physical-card review is complete.
3. **Reuse the local specialist.** The separate existing worktree is
   `/Users/rmonzingo/.codex/worktrees/local-card-grader/gents-rust-lab`. It already
   has the pinned DINOv2-small encoder, paired features, regularized overall
   regression, runtime image processing and a Rust API. Reuse its installed
   88,249,960-byte encoder at revision
   `ed25f3a31f01632728cabb09d1542f84ab7b0056`. Start with a frozen encoder and the
   overall ridge head. Add a separately typed overall-only importer alongside
   the reviewed-annotation importer; do not manufacture reviewed polygons or
   finalized subgrades to satisfy the older input contract. All unavailable
   region targets remain null. Candidate training and inspection stay offline
   and cannot mark the serving model qualified.
4. **Measure before adding complexity.** On development data, compare ridge to
   a constant-grade baseline and, if warranted, a small ordinal classification
   head. Use the same verified splits and preprocessing. Check errors by grade,
   era, sport/non-sport and capture source, with sample counts. Use year/category
   only if trustworthy metadata improves held-out development results; unknown
   metadata remains unknown. The current encoder reduces images to 224 pixels;
   subtle defects may be lost. Evaluate additional deterministic high-resolution
   corner/edge views or partial encoder fine-tuning only after observing this
   failure on development data. Unscored views may feed the paired overall
   predictor after provenance/geometry checks; they are never subgrade targets.
5. **Establish the raw-card domain.** Slab-only evaluation cannot qualify raw
   phone-photo use. Collect front/back raw captures linked to later real PSA
   outcomes through owned cards or a consenting partner/client. A proposed
   200–500-card pilot tests capture failures and learning curves; it is not a
   guaranteed sufficient cohort. Reserve separate physical cards for raw-domain
   calibration and final testing. Any raw examples used for training belong to
   a third disjoint group. No need to recreate all region annotations first.
6. **Calibrate and qualify the available output.** Freeze acceptance thresholds
   and the exact evaluation protocol before final testing. Report MAE,
   exact-outcome and within-one-numeric-grade-point accuracy, confusion by grade,
   abstention/recapture rate, subgroup sample counts and uncertainty. Fit interval
   calibration on calibration data only. A classifier can additionally support
   independently assessed exact/within-one probabilities; ridge alone supplies
   no validated exact-grade probability. Report empirical raw-card coverage and
   interval width. Leave confidence null until supported in the target domain;
   never convert geometry scores or model certainty into an accuracy percentage.
7. **Serve through the existing API.** Preserve the Rust `card-grader` binary,
   `POST /v1/grades`, `X-API-Key`, paired PNG/JPEG data URLs, one admitted request,
   existing size/time/rate limits, client isolation, private persistence and
   exact completed-result replay. Keep `gradeDebug.rawEstimate` and `finalGrade`;
   retain missing category fields as null with reasons. Add calibrated interval/
   probability/version fields through an explicit contract and worker-protocol
   revision. Keep the existing qualification gates; a candidate must continue
   to fail serving readiness. One deterministic image pipeline and model call
   per uncached pair suffices; CEO/LLM agents are unnecessary per scan. An MCP
   tool can later call this same constrained API without gaining company-owner
   or training-storage access. A public client keeps its long-lived API key on
   its backend. Measure p50/p95 upload-to-result latency, memory and sustained
   scan load before choosing hosting. No paid fallback is configured.

PSA's published grade definitions describe combinations of condition factors;
they do not supply this project's numeric subgrade aggregation formula. Predict
the overall distribution directly rather than average invented subgrades.
Centering measurements can be added where borders permit a validated geometric
measurement. Corners/edges/surface scores require separate reviewed labels and
evaluation. Two photographs may not show all surface damage; return recapture
or insufficient evidence when appropriate. Authenticity/alteration detection is
a separate unqualified capability. See [PSA standards](https://www.psacard.com/gradingstandards)
and the [probability calibration reference](https://proceedings.mlr.press/v70/guo17a.html).

## Implemented slices and remaining work

December 15: the existing attached specialist at
`/Users/rmonzingo/.codex/worktrees/local-card-grader/gents-rust-lab` now includes
both the overall-only importer and a shared DINOv2 multi-task trainer with twenty
masked region heads, learned overall aggregation, optional last-block
fine-tuning, bounded supervision, SafeTensors artifacts and an existing-worker
runtime factory. Original ridge training and the independent evaluator remain
supported. The [specialist runbook](/Users/rmonzingo/.codex/worktrees/local-card-grader/gents-rust-lab/docs/card-grading-multitask-azure.md)
has commands for reviewed data, local training, Azure ML package preparation
and the unchanged local API contract. Cloud compute/job YAML and a hash-locked
Linux environment are prepared without cloud submission.

Verification passed 95 Python card tests, ten Rust API tests, an offline/locked
binary build, lint/types, cloud-package imports and published Azure YAML schemas.
A real installed-backbone CPU autograd step used synthetic pixels only. An
actual API process denied unqualified neural serving and shut down cleanly.
These results verify mechanics and controls, not a trained PSA grader.

The first real pilot reviewed 34 pairs from the 640-pair queue and admitted
12 training plus five validation pairs. Seventeen were excluded, including
three pairs showing the same side twice, undersized originals, qualified grades
and unresolved crop boundaries. All 34 admitted sides are normalized to
2048×2048 with photographic padding and a 4096×2048 paired preview. Original
files and the frozen source partitions were preserved; no test/calibration
image was downloaded or decoded.

One real MPS training job completed in 25.43 seconds, with four epochs, 48
optimizer updates and 68 encoder forwards. Best projected validation MAE was
2.2 grade points on five cards versus a 2.8-point training-median baseline;
all five replayed predictions projected to 4.5. This is a weak near-constant
candidate, not a qualified grader. Genuine regional scores and confidence
remain null. Current receipts and normalized images are in the specialist's
`data/card-grading/first-real-pilot-a8c6e3d8-9d77-4631-b6f9-7cf667a8d4aa/`.

Fresh checks passed 100 card tests, lint/format and targeted types. A local Azure
package contains the admitted images and their native/normalized lineage; no
cloud resource/upload/job, new pretrained-model download, paid runtime call or
Hub mutation occurred. The current company/default model and workspace
boundaries remain unchanged. Specialist code is not merged into this checkout.

Next bounded work:

1. Expand reviewed development images with representative low and high grades,
   retaining the frozen physical-card cohorts and explicit duplicate uncertainty.
2. Improve nested card-versus-plastic proposals and compare the next bounded
   candidate against the retained baseline on identical development identities.
3. Recover/add genuine region labels; expose only adequately supervised heads.
4. Add the neural-specific locked-holdout adapter without changing the original
   evaluator, then collect independent raw-card test/calibration evidence.
5. Qualify available outputs, calibrated uncertainty, latency/memory/capacity and
   serving scope before release. Resolve cloud upload scope, explicit budget,
   quota, Linux environment build and GPU driver compatibility before an Azure job.

Private current receipts are in the specialist's
`data/card-grading/multitask-implementation-8f1dba5b-ca8b-491d-bc99-57b9950a7619/`.
Accuracy, calibrated raw-photo confidence, production capacity and cloud cost
remain unknown. No runtime provider fees were incurred.
