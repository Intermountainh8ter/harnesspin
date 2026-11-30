//! SIMULATED scaffold-knob change: a single knob shifts every task's success
//! probability by one Normal draw; per-task verdict flips between old and new
//! scaffold are compared with flips between two reruns of the old scaffold.

use crate::mutate::Rng;
use serde_json::{json, Value};

const SHIFT_MEAN: f64 = 0.03;
const SHIFT_SD: f64 = 0.05;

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

pub fn run(seed: u64, tasks: usize, changes: usize) -> Value {
    let mut r = Rng(seed);
    let ps: Vec<f64> = (0..tasks).map(|_| beta22(&mut r)).collect();
    let n = tasks as f64;
    let (mut flip_new, mut flip_rerun) = (0.0, 0.0);
    let mut rerun_diffs = Vec::with_capacity(changes);
    let mut shifts = Vec::with_capacity(changes);
    for _ in 0..changes {
        let d = SHIFT_MEAN + SHIFT_SD * normal(&mut r);
        let (mut fn_, mut fr, mut pa, mut pa2, mut pb) = (0usize, 0usize, 0usize, 0usize, 0usize);
        for &p in &ps {
            let q = (p + d).clamp(0.0, 1.0);
            let a = unit(&mut r) < p;
            let a2 = unit(&mut r) < p;
            let b = unit(&mut r) < q;
            fn_ += (a != b) as usize;
            fr += (a != a2) as usize;
            pa += a as usize;
            pa2 += a2 as usize;
            pb += b as usize;
        }
        flip_new += fn_ as f64 / n;
        flip_rerun += fr as f64 / n;
        rerun_diffs.push((pa as f64 - pa2 as f64) / n);
        shifts.push((pb as f64 - pa as f64) / n);
    }
    let c = changes as f64;
    let mean = rerun_diffs.iter().sum::<f64>() / c;
    let sd = (rerun_diffs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / c).sqrt();
    let exceed = shifts.iter().filter(|s| s.abs() > sd).count() as f64 / c;
    let mean_shift = shifts.iter().sum::<f64>() / c;
    json!({
        "scaffold_change": {
            "flip_share_ratio": flip_new / flip_rerun,
            "flip_share_new": flip_new / c,
            "flip_share_rerun": flip_rerun / c,
            "mean_pass_rate_shift": mean_shift,
            "rerun_pass_rate_sd": sd,
            "shift_exceeds_rerun_sd_share": exceed,
        },
        "config": {"tasks": tasks, "changes": changes, "shift_mean": SHIFT_MEAN, "shift_sd": SHIFT_SD, "table": "Beta(2,2)"},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 100, 10), run(7, 100, 10));
    }

    #[test]
    fn ratio_near_one() {
        let v = run(3, 1000, 100);
        let r = v["scaffold_change"]["flip_share_ratio"].as_f64().unwrap();
        assert!(r > 0.9 && r < 1.15, "{r}");
    }
}
