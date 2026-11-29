//! SIMULATED rank flip: two responders with different mean and spread of
//! per-task success, exact pass^k (mean of p^k over the drawn tasks) for
//! k=1..trials beside coin-flip and always-pass rows, and the first k at
//! which the pass@1 ranking reverses.

use crate::mutate::Rng;
use serde_json::{json, Value};

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normal(r: &mut Rng) -> f64 {
    let (u, v) = (unit(r), unit(r));
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

/// Marsaglia-Tsang gamma(shape, 1).
fn gamma(r: &mut Rng, shape: f64) -> f64 {
    if shape < 1.0 {
        return gamma(r, shape + 1.0) * unit(r).powf(1.0 / shape);
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = normal(r);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u = unit(r);
        if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
            return d * v;
        }
    }
}

fn beta(r: &mut Rng, a: f64, b: f64) -> f64 {
    let (x, y) = (gamma(r, a), gamma(r, b));
    x / (x + y)
}

fn curve(ps: &[f64], kmax: usize) -> Vec<f64> {
    (1..=kmax)
        .map(|k| ps.iter().map(|p| p.powi(k as i32)).sum::<f64>() / ps.len() as f64)
        .collect()
}

pub fn run(seed: u64, tasks: usize, trials: usize) -> Value {
    let mut r = Rng(seed);
    let a: Vec<f64> = (0..tasks).map(|_| beta(&mut r, 1.4, 0.6)).collect();
    let b: Vec<f64> = (0..tasks).map(|_| beta(&mut r, 37.0, 13.0)).collect();
    let coin = vec![0.5; tasks];
    let always = vec![1.0; tasks];
    let (ca, cb, cc, cp) = (curve(&a, trials), curve(&b, trials), curve(&coin, trials), curve(&always, trials));
    let b_leads_p1 = cb[0] > ca[0];
    let first_flip = (0..trials).find(|&i| ca[i] > cb[i]).map(|i| i + 1);
    let coin_below = cc.iter().position(|&v| v < 0.05).map(|i| i + 1);
    json!({
        "summary": {
            "first_k_rank_flip": first_flip.map_or(Value::Null, |k| json!(k)),
            "b_leads_a_at_pass_at_1": b_leads_p1,
            "a_pass_at_1": ca[0],
            "b_pass_at_1": cb[0],
            "coin_first_k_below_0_05": coin_below.map_or(Value::Null, |k| json!(k)),
            "always_pass_min": cp.iter().cloned().fold(f64::INFINITY, f64::min),
            "tasks": tasks, "trials": trials,
        },
        "a_pass_k": ca,
        "b_pass_k": cb,
        "coin_pass_k": cc,
        "always_pass_k": cp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 10), run(7, 50, 10));
    }

    #[test]
    fn rows_and_baselines() {
        let a = run(7, 200, 20);
        assert_eq!(a["a_pass_k"].as_array().unwrap().len(), 20);
        assert!((a["summary"]["always_pass_min"].as_f64().unwrap() - 1.0).abs() < 1e-12);
        assert!(a["summary"]["b_leads_a_at_pass_at_1"].as_bool().unwrap());
        assert!(a["summary"]["a_pass_at_1"].as_f64().unwrap() > 0.5);
    }

    #[test]
    fn pass_k_nonincreasing() {
        let a = run(3, 100, 12);
        let c = a["a_pass_k"].as_array().unwrap();
        assert!(c.windows(2).all(|w| w[1].as_f64().unwrap() <= w[0].as_f64().unwrap()));
    }
}
