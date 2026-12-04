# Pre-registration additions

## 2026-11-27T06:41:48Z mutate proposal:5ce815d650e15a6c37dd3e8f63ca6c7c8f0a52eb63b01b732a65fe26bd341df5

Hypothesis: over seeded single-field mutations (200 per pinned field, each to a different non-blank value), verify returns DivergedPinned with exactly one divergence naming the mutated field and the canonical SHA-256 differs from the reference in every case; across 200 no-op controls (key reorder, whitespace) verify returns Matched with an identical hash in every case; across 200 blanking mutations of the blank-checked fields verify returns Unverified in every case.

Metric: /mutation/overall/pin_flag_rate. Expected: equals 1.0, control false-flag rate equals 0.0.

Falsifier: any non-blank single-field mutation yields Matched, an unchanged hash, or a divergence naming a different field; or any no-op control yields a non-Matched verdict or a different hash.

## 2026-11-28T00:35:51Z pin-audit proposal:3af34e2109e276a83366d19f726c3b28a37fe7870bbb8cffc3c50df893af594b

Hypothesis: verify only rejects blank pins. Across 200 seeded manifest pairs per floating-reference class (harness.commit_sha, model.revision, chat_template_sha256_hex, task.config_sha256_hex, few_shot.examples_sha256_hex), where declared and observed carry the same non-blank floating value (main, latest, HEAD, unknown, non-hex strings), verify returns Matched in every case. The same pairs with a real 40-hex or 64-hex pin also return Matched at 1.0, so Matched cannot distinguish pinned from floating rows.

Metric: /pin_audit/overall/floating_matched_rate. Expected: equals 1.0; hex-format control matched rate equals 1.0.

Falsifier: any identical-floating-reference pair yields Unverified or DivergedPinned, i.e. floating_matched_rate below 1.0.

## 2026-11-28T00:53:01Z pass-k-baseline proposal:21d3bff7f8a5693d76f0ba79032248af3b51e6c43932f6f6a5d36fcc93bd7657

Hypothesis: with 200 synthetic tasks and n=8 trials per task at seed 7, a coin-flip responder (per-trial success 0.5) has estimated pass^k (C(c,k)/C(n,k), mean over tasks) below the 0.05 floor first at k=5; the always-fail responder is below the floor at k=1.

Metric: /pass_k_baseline/coinflip/k_below_floor. Expected: equals 5 (range 4..6).

Falsifier: coinflip k_below_floor outside 4..6, or the estimated pass^k curve not decreasing monotonically in k.

## 2026-11-28T01:24:59Z floor-sweep proposal:812610e44c614c8a92f7d675ac796cba41ddaa6c1e9a11d3baf7c1da5aa72ef1

Hypothesis: with 400 synthetic tasks, 16 trials per task, seed 7, vacuous-task share 0.38 and non-vacuous per-task agent success drawn uniformly from 0.2 to 1.0, the do-nothing responder's pass^k equals the vacuous share at every k, and the agent's headline pass^k first comes within 0.05 of that floor at k=15 (range 12..16). At vacuous share 0.06 the agent stays more than 0.05 above the floor until a larger k than at 0.38, or never within 16.

Metric: /floor_sweep/0/k_at_floor (arm 0 is the 0.38 share). Expected: equals 15 (range 12..16).

Falsifier: k_at_floor for the 0.38 arm outside 12..16, or the do-nothing pass^k differing from the vacuous share at any k, or the 0.06 arm reaching the margin at a smaller k than the 0.38 arm.

## 2026-11-28T02:55:02Z scaffold-spread proposal:4ad2e61ef8a8d9f5abee405ebde85d943a54c9f7426ef9fa920d512cb28161df

Hypothesis: on a seeded synthetic task set (200 tasks, 8 trials, 6 models with a 0.03 skill step, 10 scaffold versions, each version adding a global offset drawn from U(-0.05, 0.05) and a per-task perturbation drawn from U(-0.15, 0.15) to success probability), the pairwise ranking-flip fraction when each model is scored under a randomly drawn scaffold version (unpinned) exceeds 0.10, while under one pinned version for all models it stays below 0.05. Flip fraction is averaged over 200 seeded replicates; a tied score pair counts as half a flip.

Metric: /scaffold_spread/ranking_flip_fraction_unpinned. Expected: at least 0.10 (range 0.10..0.5), above the pinned fraction.

Falsifier: ranking_flip_fraction_unpinned below 0.05, or not larger than ranking_flip_fraction_pinned.

## 2026-11-28T03:25:26Z shift-detect proposal:7fdd72a4f0cdb092c31d7cbece6076fa8e31799305dc0d5ccd5ff2ae213099ff

Hypothesis: on a seeded synthetic fixture (base per-task success drawn from U(0.2, 0.9), one trial per task per harness, a global harness shift of 0.05 plus a per-task perturbation drawn from U(-0.15, 0.15), 400 seeded replicates per fixture size, paired two-sided z-test on the success difference at alpha 0.05), the smallest fixture size on the grid 50, 100, 200, 400, 800, 1600, 3200, 6400 reaching 0.80 detection power at shift 0.05 is at least 1600 tasks, and the minimum at shift 0.10 is at most half of it.

Metric: /detection/min_tasks_shift_0_05. Expected: at least 1600 (range 1600..6400).

Falsifier: min_tasks_shift_0_05 below 1600 on the grid, or the shift 0.10 minimum above half the shift 0.05 minimum.

## 2026-11-28T04:20:39Z canary-power proposal:0e546e6cbb1f0460922b8ec61365295764218293034759d0649cf81299ad74cf

Hypothesis: on a seeded synthetic fixture (baseline per-task success p drawn from U(0.6, 0.95), regressed p = max(0, p - d) with d on the grid 0.02..0.20 step 0.02, 8 trials per task per release, per-task pass^k estimated by the unbiased combinatorial estimator C(c,k)/C(8,k), paired two-sided z-test at alpha 0.05, 400 seeded replicates per cell), at k=3 with 100 canary tasks the smallest per-trial drop reaching 0.80 power is at least 0.10, and the minimum detectable drop at k=5 is no larger than at k=3 for the same task count.

Metric: /power/min_detectable_drop_k3_n100. Expected: at least 0.10 (range 0.10..0.20, grid value).

Falsifier: min_detectable_drop_k3_n100 below 0.10 on the grid, or the k=5 minimum at 100 tasks above the k=3 minimum.

## 2026-11-29T04:25:37Z harness-gap proposal:dd72167a50a0366b30174e26ec9b2976c0d9978986e7fd3d8bd1c4e53268c190

Hypothesis: with 200 tasks, 8 trials, per-task success probabilities drawn from Beta(2,2) and a harness-version shift of +0.07 clipped to [0,1] on every task, the pass^k gap between versions at k=8 is at least 1.5 times the pass@1 gap.

Metric: /pass_k/gap_ratio_at_k8. Expected: increases to at least 1.5 (range 1.5..6.0).

Falsifier: gap_ratio_at_k8 below 1.0 (pass^8 gap not larger than the pass@1 gap) at seed 7.

## 2026-11-29T15:02:06Z host-drift proposal:c9adc40dcce01e372680c4a155b689658ad99aacdd412a48dcb5cfd9a283df05

Hypothesis: In a seeded simulation of 1000 tasks with per-trial flake probability 0.05 and rebuild-grading-change probability 0.01 on 5 percent of tasks, the unpinned three-run majority-verdict flip rate between two hosts is at least 0.005 and the fully pinned flip rate is strictly lower than the unpinned rate, with non-overlapping bootstrap intervals.

Model (SIMULATED): each task has a true verdict; each trial on each host flips it with the flake probability. On the 5 percent susceptible tasks, an unpinned second host additionally flips each trial's grading with probability 0.01 (rebuilt image). Pinned image digest removes that extra term; CPU count and host class have no modelled effect, so the pinned arm differs from unpinned only through the rebuild term. Bootstrap: 1000 task resamples, 95 percent percentile interval.

Metric: /majority_verdict_flip_rate/unpinned. Expected: at least 0.005 (range 0.005..0.05), with the pinned rate lower.

Falsifier: unpinned flip rate below 0.005, or the pinned flip-rate interval overlapping the unpinned interval.

## 2026-11-29T17:44:18Z het-passk proposal:91ba37313a198f5d742df7e1d5a29d8ce290c9b4063618c1a98d1e0dd15fdc41

Hypothesis (SIMULATED): with 200 tasks, 8 trials, per-task success drawn from Beta(2,2) (mean 0.5) at seed 7, the heterogeneous pass^8 exceeds the i.i.d. pass^8 computed from the same empirical mean by at least 0.03, because E[p^k] over a spread of p is larger than (E[p])^k.

Metric: /summary/heterogeneous_minus_iid_pass_k_at_k8. Expected: positive, at least 0.03 (range 0.03..0.08).

Falsifier: a heterogeneous-minus-i.i.d. pass^8 difference below 0.03 at seed 7.

## 2026-11-29T17:58:27Z bimodal-passk proposal:f858407d1480c118ab4f4d6a5b088f48b3f8fed6aa978d1eeb1f58749d079041

Hypothesis (SIMULATED): with 200 tasks, 8 trials, seed 7, a bimodal responder (half the tasks always pass, half always fail) has pass^5 within 0.05 of 0.5, while a Beta(2,2) responder at the same empirical pass@1 has pass^5 at least 0.25 lower, so a pass^k value alone does not separate a bimodal responder from a reliable-on-half agent.

Metric: /summary/bimodal_pass_k_at_k5. Expected: between 0.45 and 0.55.

Falsifier: bimodal pass^5 outside 0.45..0.55 at seed 7, or the Beta(2,2) pass^5 within 0.25 of the bimodal pass^5.

## 2026-11-29T18:08:13Z overact-floor proposal:ff1ada4a1e449abc173cb2b02f500351b7f4af5a3331bffc1cb1408796c7b967

Hypothesis (SIMULATED): seed 7, 200 tasks, 8 trials, 30 percent of tasks need no action (a do-nothing responder passes them), per-task success on action tasks fixed at 0.8 for six responders that differ only in the per-trial probability of wrongly acting on a no-action task (0.0, 0.1, 0.2, 0.3, 0.4, 0.5): the share of the six whose headline pass^5 is below the do-nothing responder's pass^5 is between 0.33 and 0.67, so a pass^k headline alone cannot tell an over-acting agent from doing nothing.

Metric: /summary/share_models_below_do_nothing_floor_k5. Expected: between 0.33 and 0.67.

Falsifier: the share is under 0.33 or over 0.67 at seed 7.

## 2026-11-29T18:32:48Z random-floor proposal:1253ad00fd7805a9d9901e804b5651e952b2d5f68f75f84ccfea78cbe020341a

Hypothesis (SIMULATED): with 200 tasks, 8 trials, 0.38 of tasks unsolvable (pass only if the responder does not act), and a random responder that acts with probability 0.5 per trial and succeeds with probability 0.5 on solvable tasks when it acts, the random responder's pass^8 is below 0.01 while the do-nothing responder's pass^8 equals the unsolvable share, so the random policy does not share the do-nothing floor. The always-act responder (success 0.5 on solvable tasks) is also reported.

Metric: /floor/random/pass_k_at_k8. Expected: at most 0.01 (range 0.0..0.01), with do-nothing pass^8 equal to 0.38.

Falsifier: random-responder pass^8 of 0.01 or more at seed 7, or a do-nothing pass^8 different from the unsolvable share.

## 2026-11-29T21:05:36Z rank-flip proposal:149b6cd632b145715b4825c35614d6062108df159125cb7a0d14fc0b9c2a8cf3

Hypothesis (SIMULATED): with 200 tasks, 20 trials, seed 7, responder A with per-task success Beta(1.4,0.6) (mean 0.70, diffuse) and responder B with Beta(37,13) (mean 0.74, concentrated), B leads A on pass@1 but A leads B on exact pass^k (mean of p^k over the drawn tasks) from some k between 2 and 4, because E[p^k] decays slower for a spread distribution; the coin responder's pass^k is below 0.05 from k=5 and the always-pass row stays 1.0.

Metric: /summary/first_k_rank_flip. Expected: first flip k between 2 and 4.

Falsifier: B leads A at pass@1 and A never leads B at any k up to 20, or the first flip k is outside 2..4 at seed 7.

## 2026-11-29T21:09:45Z polarity-floor proposal:eb85e01bd1c494f18dee163873a1a9a5892800983e9660b1834e49a702bd9604

Hypothesis (SIMULATED): with 200 tasks, 24 wording variants, 8 trials per cell and seed 7, a model-like responder whose compliance logit is a task margin N(0,1) plus a per-variant polarity offset N(0,0.5) plus a variant-specific idiosyncratic offset N(0,0.25) has a cross-variant standard deviation of mean compliance; a polarity-only responder (same polarity offsets and tasks, no idiosyncratic term) reproduces between 0.70 and 1.00 of that standard deviation, always-comply and never-comply rows have spread 0.0, and the coin row spread is at most 0.03.

Metric: /summary/polarity_floor_share_of_spread. Expected: between 0.70 and 1.00 (closed-form variance-share expectation about 0.89).

Falsifier: a polarity-only share below 0.70 at seed 7, a coin-row cross-variant spread above 0.03, or nonzero spread in the always-comply or never-comply rows.

## 2026-11-30T00:40:00Z interval-coverage proposal:64faa2b8073c85896b38ddd035b62b160e6865cfcdb4c87b59633c3f5711db56

Hypothesis (SIMULATED): with 200 tasks drawn from Beta(2,2), 400 replicates, 500 bootstrap resamples and seed 7, a nominal 95% task-level percentile bootstrap interval on the unbiased pass^k estimator (C(c,k)/C(n,k) per task) at n=5 trials per task and k=4 covers the exact pass^k of the drawn tasks (mean of p^k) in at most 0.93 of replicates, so nominal 95% intervals undercover at few trials. Coin-flip and always-pass rows are reported as degenerate controls.

Metric: /interval_coverage/task_bootstrap/n5_k4. Expected: decrease below nominal 0.95, range 0.80 to 0.93.

Falsifier: empirical coverage at n=5, k=4 above 0.93 at seed 7 (including a Wilson interval on coverage lying wholly above 0.93).

## 2026-11-30T02:04:09Z rule-shift proposal:91a3c208d2c5c551922910ab8bca0f0de212dd838d761b8de9f52a0b5da9378a

Hypothesis (SIMULATED): on 1000 seeded transcripts (seed 7) with 10% infra-error rows, 8% timeout rows whose final state is correct in half of cases, and 20% of tasks retried once, excluding infra errors from the denominator shifts the pass rate by between 3 and 7 percentage points relative to the baseline rule set (timeout as fail, infra errors counted as fail, first attempt only), and each of the three rule toggles (timeout scored by final state, infra errors excluded, retry any-pass) shifts the pass rate by a 95% bootstrap interval (500 resamples) that excludes zero, so no single rule is negligible next to the others.

Metric: /shift/errors_excluded_pp. Expected: between 3.0 and 7.0 percentage points (positive), with the 95% bootstrap interval excluding 0.

Falsifier: errors_excluded_pp outside 3.0 to 7.0, or its 95% bootstrap interval includes 0, or any of the three per-rule intervals includes 0.

## 2026-11-30T03:43:30Z field-spread proposal:52df6d2801615eb77f7503e907f9cf6a4b7623cbd89332d164495e03ce91ae91

Hypothesis (SIMULATED): with 200 tasks, 8 trials per task, 400 replicate runs, seed 7, and score effects from three floating fields (harness version, chat template, few-shot layout) drawn N(0,0.06), N(0,0.03) and N(0,0.015) on the pass rate (base 0.5), pinning only the largest-effect field cuts the run-to-run standard deviation of pass rate to between 0.40 and 0.62 of the all-floating value (closed form about 0.51 including trial noise); pinning all three leaves only trial noise (ratio at most 0.30); a pinned-nothing control has ratio 1.0. This is a per-field decomposition distinct from the aggregate ranking-flip study 790-scaffold-spread.

Metric: /score_spread/pinned_over_floating (ratio for pinning the largest field). Expected: decrease to about 0.51, within 0.40 to 0.62.

Falsifier: pinned-largest ratio outside 0.40 to 0.62 at seed 7, or the all-pinned ratio above 0.30, or the pinned-nothing control ratio not equal to 1.0.

## 2026-11-30T04:13:59Z version-miss proposal:481bcf23dc828cd35ebba81df2ea309fa5919d6ed1da7a57c923b30dd22c4b2f

Hypothesis (SIMULATED): with 2000 seeded pairs per change class (task version, few-shot setup, max-length setting), per-pair headline-metric shift drawn from Normal(mean 0.03, sd 0.04) and a metric-only absolute tolerance of 0.02, the metric-only comparison accepts (misses) between 0.22 and 0.37 of pairs whose manifests differ in a pinned field (closed form about 0.2957), while the manifest gate flags 1.0 of them and the identical-manifest control is flagged at 0.0.

Metric: /gate/missed_share_metric_only. Expected: near 0.30, within 0.22 to 0.37; manifest gate flag rate 1.0.

Falsifier: missed_share_metric_only outside 0.22 to 0.37, or manifest gate flag rate below 1.0 on any change class.

## 2026-11-30T04:50:24Z param-drift proposal:5b276330557048efbe29af13e3f1d59d5d99898d15cd30bf6ef93db190d706e4

Hypothesis (SIMULATED): with 1000 seeded tasks whose required step count is 1 plus Poisson(14), a deterministic scripted agent passes a task iff its step count is within the step limit; lowering only the step limit from 20 to 18 reduces the pass rate by 0.07 to 0.13 (closed form about 0.0975), while the no-change rerun shows exactly 0.0 change and the manifest gate flags the drifted pair. Output-truncation and retry-count drifts are reported as secondary, unregistered parameters.

Metric: /score_change/step_limit. Expected: pass-rate drop between 0.07 and 0.13; no-change control exactly 0.0.

Falsifier: a step-limit score change outside 0.07 to 0.13, or a non-zero no-change rerun change.

## 2026-11-30T05:25:15Z knob-coverage proposal:edb3483e5d09fc1fb75f8d430897a0019421c31aca7bd161b59e6831dcc55f66

Hypothesis (SIMULATED): with 2000 seeded single-knob changes drawn uniformly from a 16-knob inventory in which 9 knobs map to a pinned RunManifest field and 7 (max-turn, timeout, tool set, locale, retry count, output truncation, env var) do not, the manifest gate flags between 0.52 and 0.60 of changes (closed form 0.5625), flags 1.0 of mapped-knob changes and 0.0 of unmapped-knob changes, and a shuffled-manifest random-flag baseline at the same overall rate flags unmapped changes at about the same rate as mapped ones, so the pin check alone leaves a measurable share of harness changes unseen.

Metric: /pin_check/flag_rate_overall. Expected: near 0.5625, within 0.52 to 0.60; unmapped-knob flag rate exactly 0.0.

Falsifier: overall flag rate outside 0.52 to 0.60, any unmapped-knob change flagged, or any mapped-knob change not flagged, at seed 7.

## 2026-11-30T05:41:59Z tool-drift proposal:46baec53397586e0cd3ecbdd83ce5937a3ef1efb0ed46d0c4e91678021d15be8

Hypothesis (SIMULATED): with 2000 seeded single tool-set changes drawn uniformly from five kinds (add, remove, rename, reorder, re-describe a tool), where only add and remove alter the pinned task field and rename, reorder and re-describe leave every pinned manifest field unchanged, the manifest gate misses a share of changes between 0.52 and 0.68 (closed form 0.6), while the identical-manifest control is flagged at 0.0.

Metric: /summary/tool_change_undetected_rate. Expected: near 0.60, within 0.52 to 0.68.

Falsifier: undetected share outside 0.52 to 0.68, or the identical-manifest control flagged above 0.0, at seed 7.

## 2026-11-30T06:01:36Z scaffold-knob proposal:fc207f0660ca6cd3261b5d3c4f9a5de4880248df065a0c01e04bf5d4508873e7

Hypothesis (SIMULATED): with 1000 tasks whose success probability is Beta(2,2), 200 single scaffold-knob changes each shifting every task's success probability by one draw from Normal(0.03, 0.05) clipped to [0,1], one trial per task per run, at seed 7, the mean verdict flip share between the old and new scaffold divided by the mean verdict flip share between two reruns of the old scaffold lies between 0.95 and 1.10 (closed form about 1.0, because a symmetric task table makes the shift invisible to verdict flips), while the pass-rate shift of the changes exceeds the rerun pass-rate standard deviation in a majority of changes.

Metric: /scaffold_change/flip_share_ratio. Expected: near 1.0, within 0.95 to 1.10.

Falsifier: the flip share ratio falls outside 0.95 to 1.10 at seed 7.

## 2026-11-30T06:24:29Z release-flip proposal:0a11b1e21ec13d19a817604b25c3239cfc67e3150c7c04f620b414f9d418e623

Hypothesis (SIMULATED): with 1000 Beta(2,2) tasks, 200 scaffold releases each shifting every task's success probability by one draw from Normal(0, 0.10) clipped to [0,1] (no aggregate gain), one trial per run and seed 7, the per-task verdict flip share between old and new release minus the flip share between two reruns of the old release is positive but below 0.008 (first-order cancellation; residual from clamping at 0 and 1), so a release with no aggregate gain is nearly invisible at the verdict level at one trial.

Metric: /flips/version_minus_rerun_floor. Expected: between 0.0 and 0.008.

Falsifier: version_minus_rerun_floor above 0.008 or below 0.0 in the seeded run.

## 2026-12-01T07:56:27Z self-inclusion proposal:213dded5cc09b710954c547a7155087ad412f136ff84c237543ebe902ecdb15f

Hypothesis (SIMULATED): with 1000 tasks drawn from a pool of 200 documents, k=5 demonstrations sampled uniformly without replacement from the full pool and seed 7, the fraction of prompts containing the document under test is within 0.02 of k/N = 0.025 (closed form), the exclusion sampler's fraction is exactly 0.0, and two manifests differing only in the pinned sampler-exclusion rule (carried in few_shot.examples_sha256_hex) have different canonical hashes with the gate returning DivergedPinned.

Metric: /leak/self_inclusion_fraction. Expected: between 0.005 and 0.045 (closed form 0.025); exclusion fraction equals 0.0.

Falsifier: unexcluded fraction outside 0.005 to 0.045, exclusion fraction above 0.0, or the two manifests hash identically.

## 2026-12-02T10:42:00Z batch-flip proposal:b864cc4bd2b53c5e8f82b258a974857a2531aecd2589e0c3ea16dcae37854f3a

Hypothesis (SIMULATED): with 10000 seeded paired rows (batch size 1 against batched), a genuine behavioural flip probability of 0.002 and an independent spurious label-difference probability of 0.006 per row, the adjudicated genuine share of raw flags is within 0.15 to 0.35 (closed form about 0.25), the raw flag rate exceeds the genuine flip rate by a factor of at least 2.5, and the batch-invariant arm flags 0 rows.

Metric: /flip/adjudicated_share_of_raw. Expected: near 0.25, within 0.15 to 0.35.

Falsifier: adjudicated share outside 0.15 to 0.35, or the batch-invariant arm flags any row, at seed 7.

## 2026-12-02T11:18:02Z order-flip proposal:fc9a43bc63165b99dd4738ea1535d87813b457fd597e6f41f4dd8ec32393cb81

Hypothesis (SIMULATED): with 10000 paired rows of two identical configurations, an independent order-shuffle flip probability of 0.04, a cold-cache flip probability of 0.045 and seed 7, the combined raw flag rate is between 0.07 and 0.10 (closed form 1-(1-0.04)(1-0.045)), below the sum of the two single-factor rates, and the fixed-order warm-cache control flags 0 rows.

Metric: /flag_rate/combined. Expected: between 0.07 and 0.10, below the sum of the single-factor rates.

Falsifier: combined raw flag rate outside 0.07 to 0.10, or at least the sum of the single-factor rates, or any flagged row in the fixed-order warm-cache control.

## 2026-12-04T12:49:58Z run-select proposal:f90bd4e09726d26f22b226654b2533fb260e8f69ccb3a455f211677b095cec2e

Hypothesis (SIMULATED): with 200 tasks, per-task success probabilities drawn from Beta(2,2) for system A (B is A shifted +0.01, clipped to [0,1]), one trial per task per run and 2000 replicates at seed 7, a report that uses one run per system ranks the truly lower system first in 0.35 to 0.45 of replicates (closed form near 0.41; ties count half), and reporting the best of 10 runs per system does not bring that share below 0.30.

Metric: /run_selection/r1/flip_share. Expected: between 0.35 and 0.45; best-of-10 share (/run_selection/r10/flip_share) at or above 0.30.

Falsifier: one-run flip share outside 0.35 to 0.45, or best-of-10 flip share below 0.30.
