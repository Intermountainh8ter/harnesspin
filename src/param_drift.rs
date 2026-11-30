//! SIMULATED harness-parameter drift: a deterministic scripted agent solves a
//! seeded task set; one harness parameter (step limit, output truncation,
//! retry count) changes at a time and the pass-rate change is reported
//! against a no-change rerun and the manifest gate.

use crate::mutate::{mutate_field, reference, Rng};
use crate::{verify, Verdict};
use serde_json::{json, Value};

const STEP_MEAN: f64 = 14.0;
const STEP_LIMIT_BASE: u32 = 20;
const STEP_LIMIT_DRIFT: u32 = 18;
const OUT_BASE: u32 = 800;
const OUT_DRIFT: u32 = 700;
const RETRY_BASE: u32 = 2;
const RETRY_DRIFT: u32 = 1;
const ATTEMPT_P: f64 = 0.8;

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn poisson(r: &mut Rng, mean: f64) -> u32 {
    let l = (-mean).exp();
    let (mut k, mut p) = (0u32, 1.0);
    loop {
        p *= unit(r);
        if p <= l {
            return k;
        }
        k += 1;
    }
}

fn poisson_cdf(mean: f64, k: u32) -> f64 {
    let (mut term, mut sum) = ((-mean).exp(), 0.0);
    for i in 0..=k {
        if i > 0 {
            term *= mean / i as f64;
        }
        sum += term;
    }
    sum
}

/// Closed-form pass-rate drop for the step-limit drift (steps = 1 + Poisson).
pub fn closed_form_step_limit() -> f64 {
    poisson_cdf(STEP_MEAN, STEP_LIMIT_BASE - 1) - poisson_cdf(STEP_MEAN, STEP_LIMIT_DRIFT - 1)
}

struct Task {
    steps: u32,
    out_len: u32,
    attempts: [bool; 3],
}

fn draw(r: &mut Rng) -> Task {
    let steps = 1 + poisson(r, STEP_MEAN);
    let out_len = 100 + r.below(900) as u32;
    let mut attempts = [false; 3];
    for a in attempts.iter_mut() {
        *a = unit(r) < ATTEMPT_P;
    }
    Task { steps, out_len, attempts }
}

fn passes(t: &Task, step_limit: u32, out_limit: u32, retries: u32) -> bool {
    t.steps <= step_limit
        && t.out_len <= out_limit
        && t.attempts.iter().take(retries as usize + 1).any(|&a| a)
}

fn rate(ts: &[Task], sl: u32, ol: u32, rt: u32) -> f64 {
    ts.iter().filter(|t| passes(t, sl, ol, rt)).count() as f64 / ts.len() as f64
}

pub fn run(seed: u64, tasks: usize) -> Value {
    let mut r = Rng(seed);
    let ts: Vec<Task> = (0..tasks).map(|_| draw(&mut r)).collect();
    let (sl, ol, rt) = (STEP_LIMIT_BASE, OUT_BASE, RETRY_BASE);
    let base = rate(&ts, sl, ol, rt);
    let rerun = rate(&ts, sl, ol, rt);
    let step = rate(&ts, STEP_LIMIT_DRIFT, ol, rt);
    let trunc = rate(&ts, sl, OUT_DRIFT, rt);
    let retry = rate(&ts, sl, ol, RETRY_DRIFT);

    let a = reference(&mut r);
    let b = mutate_field(&a, "sampling", &mut r);
    let flagged = matches!(verify(&a, &b), Verdict::DivergedPinned { .. });
    let ctl_flagged = matches!(verify(&a, &a.clone()), Verdict::DivergedPinned { .. });

    json!({
        "baseline_pass_rate": base,
        "score_change": {
            "step_limit": base - step,
            "output_truncation": base - trunc,
            "retry_count": base - retry,
            "no_change_rerun": base - rerun,
        },
        "closed_form_step_limit": closed_form_step_limit(),
        "manifest_gate": {
            "drifted_pair_flagged": flagged,
            "identical_pair_flagged": ctl_flagged,
        },
        "config": {
            "tasks": tasks, "step_mean": STEP_MEAN,
            "step_limit": [STEP_LIMIT_BASE, STEP_LIMIT_DRIFT],
            "output_limit": [OUT_BASE, OUT_DRIFT],
            "retries": [RETRY_BASE, RETRY_DRIFT],
            "attempt_success_p": ATTEMPT_P,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 100), run(7, 100));
    }

    #[test]
    fn closed_form_in_range() {
        let c = closed_form_step_limit();
        assert!(c > 0.07 && c < 0.13);
    }

    #[test]
    fn control_zero_and_gate_flags() {
        let v = run(3, 500);
        assert_eq!(v["score_change"]["no_change_rerun"], 0.0);
        assert_eq!(v["manifest_gate"]["drifted_pair_flagged"], true);
        assert_eq!(v["manifest_gate"]["identical_pair_flagged"], false);
        assert!(v["score_change"]["step_limit"].as_f64().unwrap() >= 0.0);
    }
}
