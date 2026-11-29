//! SIMULATED bimodal-responder pass^k: half the tasks always pass, half
//! always fail, versus coin-flip and Beta(2,2) responders, with the first k
//! at which each falls below a stated reference row.

use crate::mutate::Rng;
use crate::pass_k::pass_hat_k;
use serde_json::{json, Value};

const REFERENCE: f64 = 0.25;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

fn beta22(r: &mut Rng) -> f64 {
    let mut v = [unit(r), unit(r), unit(r)];
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[1]
}

fn successes(r: &mut Rng, p: f64, trials: usize) -> usize {
    (0..trials).filter(|_| unit(r) < p).count()
}

fn curve(counts: &[usize], trials: usize) -> Vec<f64> {
    (1..=trials)
        .map(|k| counts.iter().map(|&c| pass_hat_k(c, trials, k)).sum::<f64>() / counts.len() as f64)
        .collect()
}

/// First k (1-based) with value below the reference, or null.
fn first_below(c: &[f64]) -> Value {
    match c.iter().position(|&v| v < REFERENCE) {
        Some(i) => json!(i + 1),
        None => Value::Null,
    }
}

pub fn run(seed: u64, tasks: usize, trials: usize) -> Value {
    let mut r = Rng(seed);
    let bimodal: Vec<usize> = (0..tasks).map(|i| if i < tasks / 2 { trials } else { 0 }).collect();
    let beta: Vec<usize> = (0..tasks)
        .map(|_| {
            let p = beta22(&mut r);
            successes(&mut r, p, trials)
        })
        .collect();
    let coin: Vec<usize> = (0..tasks).map(|_| successes(&mut r, 0.5, trials)).collect();
    let (b, h, c) = (curve(&bimodal, trials), curve(&beta, trials), curve(&coin, trials));
    let k5 = 4.min(trials - 1);
    let p1 = |x: &[usize]| x.iter().sum::<usize>() as f64 / (tasks * trials) as f64;
    json!({
        "summary": {
            "bimodal_pass_k_at_k5": b[k5],
            "beta22_pass_k_at_k5": h[k5],
            "coin_flip_pass_k_at_k5": c[k5],
            "bimodal_minus_beta22_at_k5": b[k5] - h[k5],
            "bimodal_pass_at_1": p1(&bimodal),
            "beta22_pass_at_1": p1(&beta),
            "reference_row": REFERENCE,
            "bimodal_first_k_below_reference": first_below(&b),
            "beta22_first_k_below_reference": first_below(&h),
            "coin_flip_first_k_below_reference": first_below(&c),
            "tasks": tasks, "trials": trials,
        },
        "bimodal_pass_k": b,
        "beta22_pass_k": h,
        "coin_flip_pass_k": c,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 8), run(7, 50, 8));
    }

    #[test]
    fn bimodal_flat_and_beta_falls() {
        let a = run(7, 200, 8);
        assert!((a["summary"]["bimodal_pass_k_at_k5"].as_f64().unwrap() - 0.5).abs() < 1e-9);
        assert!(a["summary"]["bimodal_minus_beta22_at_k5"].as_f64().unwrap() > 0.25);
        assert!(a["summary"]["bimodal_first_k_below_reference"].is_null());
    }
}
