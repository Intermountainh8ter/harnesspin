# harnesspin

**Pre-registered eval-harness run manifest.** Pin the harness commit,
task config, model, chat template, sampling, few-shot setup, and
metrics; emit a canonical SHA-256; compare a declared manifest to the
one the run actually emitted; apply a pre-reg comparability gate.
harnesspin does not run models or benchmarks — it is the manifest
layer between a harness and the rows the harness emits.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

Every published leaderboard number depends on an eval harness, a task
config, a chat template, and a few-shot layout — but published numbers
rarely pin all of them, and silently non-comparable rows are routine.
lm-evaluation-harness changes its default chat template between
commits. HELM task configs resolve differently against different model
tokenisers. "k=5 few-shot MMLU" is a very different row depending on
which five exemplars the harness happened to pick that day. harnesspin
is the one-field hash and the one-verdict gate that lets a reviewer
tell a replicated row from a lookalike.

## What is in this scaffold

- `RunManifest { harness, task, model, chat_template_sha256_hex, sampling, few_shot, metrics }`
  — the seven pinned fields that make a row comparable to the paper's
  number (pre-reg §2).
- `canonical_sha256_hex(&manifest)` — SHA-256 over sorted-keys,
  whitespace-free JSON; the one-value row key (§6).
- `compare(declared, observed) -> Vec<Divergence>` — field-by-field
  diff in a fixed order; stable under input permutation.
- `verify(declared, observed) -> Verdict { Matched | DivergedPinned |
  Unverified }` — the pre-reg comparability gate (§4), with the §7
  degenerate-baseline guard applied first.
- `mutate` — model-free seeded single-field mutation study (`results/639-mutate.json`): across 1400 mutations (200 per pinned field) the pin flag rate is 1.0, the no-op control false-flag rate is 0.0, and the blanking unverified rate is 1.0.
- `pin-audit` — model-free seeded floating-reference audit (`results/755-pin-audit.json`): across 1000 identical-pin pairs (200 per class) carrying `main`, `latest`, `HEAD`, `unknown` or non-hex strings, the floating Matched rate is 1.0 and the hex-pin control Matched rate is 1.0, so Matched does not distinguish pinned from floating rows.
- `pass-k-baseline` — model-free seeded pass^k baseline (`results/759-pass-k-baseline.json`): with 200 tasks and 8 trials at seed 7, the coin-flip responder first falls below the 0.05 floor at k=4 (pass^4 0.049142857142857085), not the pre-registered k=5, though inside the 4..6 range; the always-fail responder is below the floor at k=1.
- `floor-sweep` — model-free seeded vacuous-task floor sweep (`results/767-floor-sweep.json`): with 400 tasks and 16 trials at seed 7, a do-nothing responder's pass^k equals the vacuous share at every k, and the agent's headline pass^k first comes within 0.05 of the 0.38-share floor at k=15; at share 0.06 it never comes within 0.05 by k=16.
- `scaffold-spread` — model-free seeded scaffold-version spread (`results/790-scaffold-spread.json`): with 200 tasks, 8 trials, 6 models and 10 scaffold versions at seed 7, the pairwise ranking-flip fraction is 0.10716666666666651 when each model is scored under a random scaffold version and 0.007166666666666667 under one pinned version.
- `shift-detect` — model-free seeded harness-version shift detection (`results/797-shift-detect.json`): with 400 replicates per fixture size at seed 7 and a paired one-trial two-sided z-test at 0.05, the smallest grid size reaching 0.8 power is 1600 tasks at shift 0.05 and 400 tasks at shift 0.1.
- `canary-power` — model-free seeded canary-release power (`results/810-canary-power.json`): with 8 trials per task, 400 replicates at seed 7 and a paired two-sided z-test at 0.05 on per-task pass^k estimates, the smallest per-trial drop reaching 0.8 power at 100 canary tasks is 0.06 at k=3 and 0.08 at k=5; the pre-registered expectation (at least 0.10 at k=3, k=5 no larger than k=3) was not met.
- `harness-gap` — model-free seeded harness-version gap (`results/840-harness-gap.json`): with 200 tasks, 8 trials, Beta(2,2) per-task success and a +0.07 shift clipped to [0,1] at seed 7, the pass^8 gap is 0.03 against a pass@1 gap of 0.050625, a ratio of 0.5925925925925909; the pre-registered expectation (ratio at least 1.5 at k=8) was not met and the falsifier (ratio below 1.0) fired.
- `host-drift` — SIMULATED model-free seeded host-drift study (`results/946-host-drift.json`): with 1000 tasks, three runs per task and seed 7, the unpinned majority-verdict flip rate between two hosts is 0.017 (95% interval 0.01 to 0.025) and the pinned rate is 0.017 (95% interval 0.01 to 0.026); the intervals overlap and the pinned rate is not lower, so the falsifier fired and the rebuild term at the registered size is not distinguishable from flake noise.
- `het-passk` — SIMULATED model-free seeded heterogeneity check (`results/980-het-passk.json`): with 200 tasks, 8 trials, Beta(2,2) per-task success and seed 7, the heterogeneous pass^8 is 0.08 against an i.i.d. pass^8 of 0.004948320630420375 at the same empirical mean 0.515, a difference of 0.07505167936957963; the coin-flip responder's pass^8 is 0.0 and the always-pass responder's is 1.0.
- `bimodal-passk` — SIMULATED model-free seeded bimodal-responder check (`results/983-bimodal-passk.json`): with 200 tasks, 8 trials and seed 7, a responder that always passes half the tasks and always fails the rest has pass^5 of 0.5 against 0.1099107142857143 for a Beta(2,2) responder (pass@1 0.516875), a difference of 0.3900892857142857; the Beta(2,2) curve first falls below the 0.25 reference row at k=3 and the coin-flip responder at k=2, while the bimodal curve never does, so the pre-registered expectation (bimodal pass^5 between 0.45 and 0.55) held and the falsifier did not fire.
- `overact-floor` — SIMULATED model-free seeded over-action check (`results/984-overact-floor.json`): with 200 tasks, 8 trials, 0.3 of tasks needing no action and seed 7, the do-nothing responder's pass^5 is 0.3 and the share of six responders (over-action probability 0.0 to 0.5, action-task success 0.8) below it is 0.5, so the pre-registered expectation (share between 0.33 and 0.67) held and the falsifier did not fire.
- `random-floor` — SIMULATED model-free seeded random-responder floor (`results/989-random-floor.json`): with 200 tasks, 8 trials, 0.38 of tasks unsolvable and seed 7, the do-nothing responder's pass^8 is 0.38 and the random responder's (acts with probability 0.5, succeeds with probability 0.5 on solvable tasks) is 0.0, as is the always-act responder's, so the pre-registered expectation (random pass^8 at most 0.01) held and the falsifier did not fire.
- `rank-flip` — SIMULATED model-free seeded rank-flip check (`results/1017-rank-flip.json`): with 200 tasks, 20 trials and seed 7, responder B (Beta(37,13), concentrated) leads responder A (Beta(1.4,0.6), diffuse) on pass@1 (0.7422885944565184 against 0.6916353911171598) and the ranking first reverses at k=3, inside the pre-registered 2..4 range; the coin responder first falls below 0.05 at k=5 and the always-pass row stays at 1.0, so the pre-registered expectation held and the falsifier did not fire.
- `polarity-floor` — SIMULATED model-free seeded polarity-floor check (`results/1018-polarity-floor.json`): with 200 tasks, 24 wording variants, 8 trials and seed 7, a polarity-only responder reproduces 0.8524617631927139 of the model-like responder's cross-variant spread of compliance (95% interval 0.8050286739237774 to 0.9096809946778781 over tasks; closed form 0.8944271909999159), the coin row's spread is 0.010126995911703131 and the always-comply and never-comply rows are 0.0, so the pre-registered expectation (share 0.70 to 1.00) held and the falsifier did not fire.
- `interval-coverage` — SIMULATED model-free seeded interval-coverage check (`results/1053-interval-coverage.json`): with 200 tasks, 400 replicates, 500 bootstrap resamples, 5 trials per task, k=4 and seed 7, a nominal 0.95 task-level percentile bootstrap interval on the unbiased pass^k estimator covers the exact pass^k of the drawn tasks in 0.98 of replicates (Wilson interval 0.9610361296222221 to 0.9898317354020845); the pre-registered expectation (at most 0.93) was not met and the falsifier fired. The always-pass row covers at 1.0 and the coin-flip row at 0.9375.
- `rule-shift` — SIMULATED model-free seeded harness-rule shift (`results/1072-rule-shift.json`): with 1000 transcripts, 500 bootstrap resamples and seed 7, excluding infra errors from the denominator shifts the pass rate by 5.249834619625138 percentage points (95% interval 4.269565217391302 to 6.34692737430167), scoring timeouts by final state by 3.0000000000000027 percentage points and counting any retry pass by 5.899999999999994 percentage points; all three intervals exclude zero, so the pre-registered expectation (errors-excluded shift 3.0 to 7.0 percentage points) held and the falsifier did not fire.
- `field-spread` — SIMULATED model-free seeded floating-field spread (`results/1093-field-spread.json`): with 200 tasks, 8 trials, 400 replicates and seed 7, pinning only the largest-effect field (harness version) cuts the run-to-run pass-rate standard deviation to 0.5073430045876611 of the all-floating value (closed form 0.5123319186605116), pinning all three fields leaves 0.16979859950401946 and the pinned-nothing control is 1.0, so the pre-registered expectation (0.40 to 0.62) held and the falsifier did not fire.
- `version-miss` — SIMULATED model-free seeded version-change miss (`results/1099-version-miss.json`): with 2000 pairs per change class (task version, few-shot setup, max length), metric shift drawn from Normal(0.03, 0.04) and a metric-only tolerance of 0.02, the metric-only comparison misses 0.291 of pairs whose manifests differ (closed form 0.29564388711051026) while the manifest gate flags 1.0 of them and the identical-manifest control is flagged at 0.0; the pre-registered expectation (0.22 to 0.37) held and the falsifier did not fire.
- `param-drift` — SIMULATED model-free seeded harness-parameter drift (`results/1106-param-drift.json`): with 1000 tasks and seed 7, lowering only the step limit from 20 to 18 changes the pass rate by 0.06899999999999995 (closed form 0.0962944405226297) and the no-change rerun by 0.0; the manifest gate flags the drifted pair; the pre-registered expectation (0.07 to 0.13) was not met and the falsifier fired.
- `knob-coverage` — SIMULATED model-free seeded knob coverage (`results/1115-knob-coverage.json`): with 2000 single-knob changes drawn from a 16-knob inventory (9 mapped to a pinned manifest field, 7 not) at seed 7, the manifest gate flags 0.577 of changes overall (closed form 0.5625), 1.0 of mapped-knob changes and 0.0 of unmapped-knob changes, while a shuffled-manifest baseline flags 0.5823223570190641 of mapped and 0.5543735224586288 of unmapped changes; the pre-registered expectation (0.52 to 0.60) held and the falsifier did not fire.
- `tool-drift` — SIMULATED model-free seeded tool-set drift (`results/1119-tool-drift.json`): with 2000 single tool-set changes (add, remove, rename, reorder, re-describe; only add and remove alter a pinned field) at seed 7, the manifest gate misses 0.6134999999999999 of changes (closed form 0.6) and flags 0.3865, while the identical-manifest control is flagged at 0.0; the pre-registered expectation (0.52 to 0.68) held and the falsifier did not fire.
- `scaffold-knob` — SIMULATED model-free seeded scaffold-knob change (`results/1124-scaffold-knob.json`): with 1000 Beta(2,2) tasks, 200 single-knob changes shifting every task's success probability by a Normal(0.03, 0.05) draw, one trial per run and seed 7, the verdict flip share between old and new scaffold is 0.40081000000000017 against 0.40068000000000015 between reruns, a ratio of 1.000324448437656; the pass-rate shift is 0.0301 on average and exceeds the rerun pass-rate standard deviation (0.020887601585629693) in 0.78 of changes, so the pre-registered expectation (ratio 0.95 to 1.10) held and the falsifier did not fire.
- `release-flip` — SIMULATED model-free seeded release flip (`results/1128-release-flip.json`): with 1000 Beta(2,2) tasks, 200 zero-mean Normal(0, 0.10) per-task-shift releases, one trial per run and seed 7, the verdict flip share is 0.4009050000000001 between old and new release against 0.40068000000000015 between reruns, an excess of 0.00022499999999997522; the pre-registered expectation (0.0 to 0.008) held and the falsifier did not fire.
- `self-inclusion` — SIMULATED model-free seeded few-shot self-inclusion (`results/1366-self-inclusion.json`): with 1000 tasks, a pool of 200 documents, k=5 and seed 7, a sampler that does not exclude the document under test includes it in 0.023 of prompts (closed form 0.025) and the exclusion sampler in 0.0; two manifests differing only in the pinned exclusion rule hash differently and the gate returns DivergedPinned, so the pre-registered expectation (0.005 to 0.045) held and the falsifier did not fire.
- `batch-flip` — SIMULATED model-free seeded batch-size flip adjudication (`results/1569-batch-flip.json`): with 10000 paired rows, a genuine flip probability of 0.002, a spurious label-difference probability of 0.006 and seed 7, 84 rows are raw-flagged and 15 are genuine, so the adjudicated genuine share of raw flags is 0.17857142857142858 (closed form 0.25037556334501754) and the raw flag rate is 5.6 times the genuine flip rate; the batch-invariant arm flags 0 rows, so the pre-registered expectation (share 0.15 to 0.35) held and the falsifier did not fire.
- `order-flip` — SIMULATED model-free seeded request-order and cold-cache flip check (`results/1577-order-flip.json`): with 10000 paired rows of identical configurations and seed 7, the combined raw flag rate is 0.0851 (closed form 0.08320000000000005) against a sum of single-factor rates of 0.087 (order-only 0.0393, cold-only 0.0477), and the fixed-order warm-cache control flags 0 rows, so the pre-registered expectation (combined 0.07 to 0.10, below the sum) held and the falsifier did not fire.
- `run-select` — SIMULATED model-free seeded run selection (`results/1693-run-select.json`): with 200 tasks, 2000 replicates, Beta(2,2) per-task success, a +0.01 shift for the second system and seed 7, ranking by one reported run per system puts the truly lower system first in 0.402 of replicates and ranking by the best of 10 runs per system in 0.3385, so the pre-registered expectation (one-run share 0.35 to 0.45, best-of-10 at least 0.30) held and the falsifier did not fire.
- CLI: `canon`, `compare`, `verify`, `mutate`, `pin-audit`, `pass-k-baseline`, `floor-sweep`, `scaffold-spread`, `shift-detect`, `canary-power`, `harness-gap`, `host-drift`, `het-passk`, `bimodal-passk`, `overact-floor`, `random-floor`, `rank-flip`, `polarity-floor`, `interval-coverage`, `rule-shift`, `field-spread`, `version-miss`, `param-drift`, `knob-coverage`, `tool-drift`, `scaffold-knob`, `release-flip`, `self-inclusion`, `batch-flip`, `order-flip`, `run-select`, `version`. Exit codes 0/1/2 for
  Matched/Diverged/Unverified so a CI job can gate on them.

## What is openly deferred (see §10)

- No live-harness adapter. A future `harnesspin observe` will spawn a
  harness and emit the observed manifest; the scaffold reads a JSON
  the caller produced.
- No cross-crate manifest import. A jailbreakreplay `ReplicationReport`
  carries most of the pinned fields; `from-replication` would lift
  those into a `RunManifest` without re-authoring.
- No manifest-authoring helper. A `harnesspin init` that scans a
  running harness is deferred.

## Related

Part of the [bench](https://github.com/Intermountainh8ter?tab=repositories)
suite of pre-registered audit crates: alongside contamcheck,
jailbreakreplay, toolguard, guardaudit, agentreplay, budgetguard,
shadowtrack, kernelwitness, provenancepack, attestchain.

## License

MIT.
