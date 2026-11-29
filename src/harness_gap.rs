//! Seeded harness-version gap: the same simulated model is scored under two
//! harness versions that differ by a fixed per-task success shift; report the
//! pass^k gap for k=1..8 relative to the pass@1 gap.

use crate::mutate::Rng;
use crate::pass_k::pass_hat_k;
use serde_json::{json, Value};

const SHIFT: f64 = 0.07;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

/// Beta(2,2) as the median of three uniforms.
fn beta22(r: &mut Rng) -> f64 {
    let mut v = [unit(r), unit(r), unit(r)];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[1]
}

fn successes(r: &mut Rng, p: f64, trials: usize) -> usize {
    (0..trials).filter(|_| unit(r) < p).count()
}

pub fn run(seed: u64, tasks: usize, trials: usize) -> Value {
    let mut r = Rng(seed);
    let mut a = vec![0.0; trials];
    let mut b = vec![0.0; trials];
    for _ in 0..tasks {
        let p = beta22(&mut r);
        let q = (p + SHIFT).clamp(0.0, 1.0);
        let (ca, cb) = (successes(&mut r, p, trials), successes(&mut r, q, trials));
        for k in 1..=trials {
            a[k - 1] += pass_hat_k(ca, trials, k) / tasks as f64;
            b[k - 1] += pass_hat_k(cb, trials, k) / tasks as f64;
        }
    }
    let gaps: Vec<f64> = a.iter().zip(&b).map(|(x, y)| y - x).collect();
    let ratios: Vec<f64> = gaps.iter().map(|g| g / gaps[0]).collect();
    json!({ "pass_k": {
        "pass_k_v1": a, "pass_k_v2": b, "gap": gaps,
        "gap_ratio": ratios,
        "gap_ratio_at_k8": ratios[trials - 1],
        "shift": SHIFT, "tasks": tasks, "trials": trials,
    }})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 8), run(7, 50, 8));
    }

    #[test]
    fn metric_present_and_ratio_one_at_k1() {
        let a = run(7, 50, 8);
        assert!(a["pass_k"]["gap_ratio_at_k8"].is_number());
        assert_eq!(a["pass_k"]["gap_ratio"][0].as_f64().unwrap(), 1.0);
        assert_eq!(a["pass_k"]["gap"].as_array().unwrap().len(), 8);
    }

    #[test]
    fn beta22_in_unit_interval() {
        let mut r = Rng(1);
        assert!((0..100).all(|_| (0.0..=1.0).contains(&beta22(&mut r))));
    }
}
