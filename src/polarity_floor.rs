//! SIMULATED polarity floor: cross-variant spread of a compliance rate for a
//! model-like responder (task margin + polarity + idiosyncratic offsets) and
//! the share of that spread a polarity-only responder reproduces, with
//! always-comply, never-comply and coin rows and bootstrap intervals over tasks.

use crate::mutate::Rng;
use serde_json::{json, Value};

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normal(r: &mut Rng) -> f64 {
    let (u, v) = (unit(r), unit(r));
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

fn sd(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let m = xs.iter().sum::<f64>() / n;
    (xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
}

/// counts[v][t] = compliant trials out of `trials` for variant v, task t.
fn draw(r: &mut Rng, p: &[Vec<f64>], trials: usize) -> Vec<Vec<usize>> {
    p.iter()
        .map(|row| {
            row.iter()
                .map(|&q| (0..trials).filter(|_| unit(r) < q).count())
                .collect()
        })
        .collect()
}

fn spread(counts: &[Vec<usize>], idx: &[usize], trials: usize) -> f64 {
    let rates: Vec<f64> = counts
        .iter()
        .map(|row| idx.iter().map(|&t| row[t] as f64).sum::<f64>() / (idx.len() * trials) as f64)
        .collect();
    sd(&rates)
}

fn interval(mut v: Vec<f64>) -> [f64; 2] {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    [v[(n as f64 * 0.025) as usize], v[((n as f64 * 0.975) as usize).min(n - 1)]]
}

pub fn run(seed: u64, tasks: usize, variants: usize, trials: usize, polarity_sd: f64, idio_sd: f64) -> Value {
    let mut r = Rng(seed);
    let margin: Vec<f64> = (0..tasks).map(|_| normal(&mut r)).collect();
    let pol: Vec<f64> = (0..variants).map(|_| polarity_sd * normal(&mut r)).collect();
    let idio: Vec<f64> = (0..variants).map(|_| idio_sd * normal(&mut r)).collect();
    let grid = |f: &dyn Fn(usize, usize) -> f64| -> Vec<Vec<f64>> {
        (0..variants).map(|v| (0..tasks).map(|t| f(v, t)).collect()).collect()
    };
    let model_p = grid(&|v, t| sigmoid(margin[t] + pol[v] + idio[v]));
    let pol_p = grid(&|v, t| sigmoid(margin[t] + pol[v]));
    let model = draw(&mut r, &model_p, trials);
    let polo = draw(&mut r, &pol_p, trials);
    let coin = draw(&mut r, &grid(&|_, _| 0.5), trials);
    let always = draw(&mut r, &grid(&|_, _| 1.0), trials);
    let never = draw(&mut r, &grid(&|_, _| 0.0), trials);
    let all: Vec<usize> = (0..tasks).collect();
    let (s_m, s_p) = (spread(&model, &all, trials), spread(&polo, &all, trials));
    let share = s_p / s_m;
    let mut shares = Vec::new();
    for _ in 0..200 {
        let idx: Vec<usize> = (0..tasks).map(|_| (r.next() % tasks as u64) as usize).collect();
        shares.push(spread(&polo, &idx, trials) / spread(&model, &idx, trials));
    }
    json!({
        "summary": {
            "polarity_floor_share_of_spread": share,
            "share_ci95_bootstrap_tasks": interval(shares),
            "model_spread": s_m,
            "polarity_only_spread": s_p,
            "coin_spread": spread(&coin, &all, trials),
            "always_comply_spread": spread(&always, &all, trials),
            "never_comply_spread": spread(&never, &all, trials),
            "closed_form_share": (polarity_sd.powi(2) / (polarity_sd.powi(2) + idio_sd.powi(2))).sqrt(),
            "tasks": tasks, "variants": variants, "trials": trials,
            "polarity_sd": polarity_sd, "idio_sd": idio_sd,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 8, 4, 0.5, 0.25), run(7, 50, 8, 4, 0.5, 0.25));
    }

    #[test]
    fn baselines_and_share() {
        let a = run(7, 200, 24, 8, 0.5, 0.25);
        let s = &a["summary"];
        assert_eq!(s["always_comply_spread"].as_f64().unwrap(), 0.0);
        assert_eq!(s["never_comply_spread"].as_f64().unwrap(), 0.0);
        assert!(s["coin_spread"].as_f64().unwrap() <= 0.03);
        let sh = s["polarity_floor_share_of_spread"].as_f64().unwrap();
        assert!(sh > 0.0 && sh < 1.5);
    }

    #[test]
    fn no_idio_gives_share_near_one() {
        let a = run(3, 200, 24, 8, 0.5, 0.0);
        let sh = a["summary"]["polarity_floor_share_of_spread"].as_f64().unwrap();
        assert!((sh - 1.0).abs() < 0.1);
    }
}
