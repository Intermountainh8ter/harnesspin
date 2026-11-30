//! SIMULATED interval coverage: empirical coverage of a task-level
//! percentile bootstrap interval on the unbiased pass^k estimator
//! (C(c,k)/C(n,k) per task) against the exact pass^k of the drawn tasks
//! (mean of p^k).

use crate::mutate::Rng;
use serde_json::{json, Value};

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normal(r: &mut Rng) -> f64 {
    let (u, v) = (unit(r), unit(r));
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

fn gamma(r: &mut Rng, shape: f64) -> f64 {
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = normal(r);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        if unit(r).ln() < 0.5 * x * x + d - d * v + d * v.ln() {
            return d * v;
        }
    }
}

fn beta22(r: &mut Rng) -> f64 {
    let (x, y) = (gamma(r, 2.0), gamma(r, 2.0));
    x / (x + y)
}

fn choose(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64)
}

/// Unbiased per-task pass^k estimate from c successes in n trials.
fn est(c: usize, n: usize, k: usize) -> f64 {
    choose(c, k) / choose(n, k)
}

fn wilson(hits: usize, n: usize) -> (f64, f64) {
    let (p, nf, z) = (hits as f64 / n as f64, n as f64, 1.96_f64);
    let den = 1.0 + z * z / nf;
    let mid = (p + z * z / (2.0 * nf)) / den;
    let half = z * (p * (1.0 - p) / nf + z * z / (4.0 * nf * nf)).sqrt() / den;
    (mid - half, mid + half)
}

#[derive(Clone, Copy)]
enum Pop {
    Beta22,
    Fixed(f64),
}

fn coverage(
    r: &mut Rng,
    pop: Pop,
    tasks: usize,
    reps: usize,
    boot: usize,
    n: usize,
    k: usize,
) -> Value {
    let mut hits = 0usize;
    let mut width = 0.0;
    for _ in 0..reps {
        let ps: Vec<f64> = (0..tasks)
            .map(|_| match pop {
                Pop::Beta22 => beta22(r),
                Pop::Fixed(p) => p,
            })
            .collect();
        let truth = ps.iter().map(|p| p.powi(k as i32)).sum::<f64>() / tasks as f64;
        let e: Vec<f64> = ps
            .iter()
            .map(|&p| {
                let c = (0..n).filter(|_| unit(r) < p).count();
                est(c, n, k)
            })
            .collect();
        let mut means: Vec<f64> = (0..boot)
            .map(|_| {
                (0..tasks)
                    .map(|_| e[(r.next() % tasks as u64) as usize])
                    .sum::<f64>()
                    / tasks as f64
            })
            .collect();
        means.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let lo = means[((boot as f64) * 0.025) as usize];
        let hi = means[(((boot as f64) * 0.975) as usize).min(boot - 1)];
        width += hi - lo;
        // small tolerance so a degenerate zero-width interval at the exact truth counts
        if truth >= lo - 1e-12 && truth <= hi + 1e-12 {
            hits += 1;
        }
    }
    let (wl, wh) = wilson(hits, reps);
    json!({
        "coverage": hits as f64 / reps as f64,
        "wilson_95_low": wl, "wilson_95_high": wh,
        "mean_width": width / reps as f64,
        "replicates": reps,
    })
}

pub fn run(seed: u64, tasks: usize, reps: usize, boot: usize) -> Value {
    let mut r = Rng(seed);
    let (n, k) = (5usize, 4usize);
    let task_bootstrap = json!({ "n5_k4": coverage(&mut r, Pop::Beta22, tasks, reps, boot, n, k) });
    let mut tb = task_bootstrap;
    let n5_k4 = tb["n5_k4"].clone();
    tb["n5_k4"] = n5_k4["coverage"].clone();
    json!({
        "interval_coverage": {
            "task_bootstrap": tb,
            "task_bootstrap_detail": { "n5_k4": n5_k4 },
            "coin_flip": coverage(&mut r, Pop::Fixed(0.5), tasks, reps, boot, n, k),
            "always_pass": coverage(&mut r, Pop::Fixed(1.0), tasks, reps, boot, n, k),
        },
        "config": { "tasks": tasks, "replicates": reps, "boot": boot, "trials": n, "k": k, "nominal": 0.95 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 30, 8, 40), run(7, 30, 8, 40));
    }

    #[test]
    fn estimator_values() {
        assert_eq!(est(5, 5, 4), 1.0);
        assert!((est(4, 5, 4) - 0.2).abs() < 1e-12);
        assert_eq!(est(3, 5, 4), 0.0);
    }

    #[test]
    fn always_pass_covers() {
        let a = run(7, 20, 10, 30);
        let c = &a["interval_coverage"]["always_pass"];
        assert_eq!(c["coverage"].as_f64().unwrap(), 1.0);
        let v = a["interval_coverage"]["task_bootstrap"]["n5_k4"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&v));
    }
}
