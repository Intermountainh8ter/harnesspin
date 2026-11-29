//! SIMULATED heterogeneity check for pass^k: per-task success drawn from
//! Beta(2,2) versus an i.i.d. curve at the same empirical mean, with
//! always-pass and coin-flip responder rows.

use crate::mutate::Rng;
use crate::pass_k::pass_hat_k;
use serde_json::{json, Value};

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

/// Mean pass^k (k=1..=trials) over tasks whose success counts are given.
fn curve(counts: &[usize], trials: usize) -> Vec<f64> {
    (1..=trials)
        .map(|k| counts.iter().map(|&c| pass_hat_k(c, trials, k)).sum::<f64>() / counts.len() as f64)
        .collect()
}

pub fn run(seed: u64, tasks: usize, trials: usize) -> Value {
    let mut r = Rng(seed);
    let ps: Vec<f64> = (0..tasks).map(|_| beta22(&mut r)).collect();
    let counts: Vec<usize> = ps.iter().map(|&p| successes(&mut r, p, trials)).collect();
    let het = curve(&counts, trials);
    let mean = counts.iter().sum::<usize>() as f64 / (tasks * trials) as f64;
    let iid: Vec<f64> = (1..=trials).map(|k| mean.powi(k as i32)).collect();
    let diff: Vec<f64> = het.iter().zip(&iid).map(|(a, b)| a - b).collect();
    let coin: Vec<usize> = (0..tasks).map(|_| successes(&mut r, 0.5, trials)).collect();
    let always = vec![trials; tasks];
    let k8 = trials - 1;
    json!({
        "summary": {
            "heterogeneous_minus_iid_pass_k_at_k8": diff[k8],
            "heterogeneous_pass_k_at_k8": het[k8],
            "iid_pass_k_at_k8": iid[k8],
            "empirical_mean": mean,
            "tasks": tasks, "trials": trials,
        },
        "heterogeneous_pass_k": het,
        "iid_pass_k": iid,
        "difference": diff,
        "coin_flip_pass_k": curve(&coin, trials),
        "always_pass_pass_k": curve(&always, trials),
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
    fn metric_present_and_k1_matches() {
        let a = run(7, 100, 8);
        assert!(a["summary"]["heterogeneous_minus_iid_pass_k_at_k8"].is_number());
        assert!(a["difference"][0].as_f64().unwrap().abs() < 1e-9);
        assert_eq!(a["always_pass_pass_k"][7].as_f64().unwrap(), 1.0);
    }

    #[test]
    fn heterogeneity_helps_at_high_k() {
        let a = run(7, 200, 8);
        assert!(a["summary"]["heterogeneous_minus_iid_pass_k_at_k8"].as_f64().unwrap() > 0.0);
    }
}
