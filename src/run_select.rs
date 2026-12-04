//! SIMULATED run selection: two systems 1 percentage point apart are ranked by one reported
//! run each, or by the best of m runs each; the share of replicates ranking the truly lower
//! system first is measured per m.

use crate::mutate::Rng;
use serde_json::{json, Value};

const SHIFT: f64 = 0.01;
const M_GRID: [usize; 4] = [1, 3, 5, 10];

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

fn best_of(r: &mut Rng, ps: &[f64], m: usize) -> usize {
    (0..m)
        .map(|_| ps.iter().filter(|&&p| unit(r) < p).count())
        .max()
        .unwrap()
}

pub fn run(seed: u64, tasks: usize, replicates: usize) -> Value {
    let mut r = Rng(seed);
    let mut flips = vec![0.0f64; M_GRID.len()];
    let mut strict = vec![0usize; M_GRID.len()];
    for _ in 0..replicates {
        let pa: Vec<f64> = (0..tasks).map(|_| beta22(&mut r)).collect();
        let pb: Vec<f64> = pa.iter().map(|p| (p + SHIFT).clamp(0.0, 1.0)).collect();
        for (i, &m) in M_GRID.iter().enumerate() {
            let a = best_of(&mut r, &pa, m);
            let b = best_of(&mut r, &pb, m);
            if a > b {
                flips[i] += 1.0;
                strict[i] += 1;
            } else if a == b {
                flips[i] += 0.5;
            }
        }
    }
    let n = replicates as f64;
    let mut sel = serde_json::Map::new();
    for (i, &m) in M_GRID.iter().enumerate() {
        sel.insert(
            format!("r{m}"),
            json!({"runs": m, "flip_share": flips[i] / n, "strict_flip_share": strict[i] as f64 / n}),
        );
    }
    json!({
        "run_selection": sel,
        "config": {"tasks": tasks, "replicates": replicates, "shift": SHIFT, "table": "Beta(2,2)", "ties": "count half"},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 20), run(7, 50, 20));
    }

    #[test]
    fn one_run_flip_near_half() {
        let v = run(3, 200, 300);
        let r = v["run_selection"]["r1"]["flip_share"].as_f64().unwrap();
        assert!(r > 0.3 && r < 0.5, "{r}");
    }
}
