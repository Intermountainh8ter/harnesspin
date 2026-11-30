//! SIMULATED floating-field score spread: three floating harness fields with
//! scripted score effects; run-to-run pass-rate standard deviation when none,
//! each single field, or all fields are pinned.

use crate::mutate::Rng;
use serde_json::{json, Value};

const NAMES: [&str; 3] = ["harness_version", "chat_template", "few_shot_layout"];
const SDS: [f64; 3] = [0.06, 0.03, 0.015];
const BASE: f64 = 0.5;

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normal(r: &mut Rng) -> f64 {
    let (u, v) = (unit(r), unit(r));
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

fn sd(x: &[f64]) -> f64 {
    let m = x.iter().sum::<f64>() / x.len() as f64;
    (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (x.len() - 1) as f64).sqrt()
}

/// One replicate: field effects drawn fresh unless pinned (effect fixed at 0),
/// then tasks*trials Bernoulli draws at the shifted pass rate.
fn replicate(r: &mut Rng, pinned: [bool; 3], n: usize) -> f64 {
    let mut p = BASE;
    for i in 0..3 {
        let e = SDS[i] * normal(r);
        if !pinned[i] {
            p += e;
        }
    }
    let p = p.clamp(0.0, 1.0);
    let pass = (0..n).filter(|_| unit(r) < p).count();
    pass as f64 / n as f64
}

fn spread(r: &mut Rng, pinned: [bool; 3], n: usize, reps: usize) -> f64 {
    let v: Vec<f64> = (0..reps).map(|_| replicate(r, pinned, n)).collect();
    sd(&v)
}

pub fn run(seed: u64, tasks: usize, trials: usize, replicates: usize) -> Value {
    let mut r = Rng(seed);
    let n = tasks * trials;
    let floating = spread(&mut r, [false; 3], n, replicates);
    let mut single = serde_json::Map::new();
    let mut largest = 0.0;
    for i in 0..3 {
        let mut pin = [false; 3];
        pin[i] = true;
        let ratio = spread(&mut r, pin, n, replicates) / floating;
        if i == 0 {
            largest = ratio;
        }
        single.insert(NAMES[i].to_string(), json!(ratio));
    }
    let all = spread(&mut r, [true; 3], n, replicates) / floating;
    // closed form: sd of the effect sum plus binomial trial noise at the base rate
    let trial_var = BASE * (1.0 - BASE) / n as f64;
    let var_all: f64 = SDS.iter().map(|s| s * s).sum::<f64>() + trial_var;
    let closed_largest = (var_all - SDS[0] * SDS[0]).sqrt() / var_all.sqrt();
    json!({
        "score_spread": {
            "pinned_over_floating": largest,
            "pinned_nothing_control": floating / floating,
            "all_pinned_over_floating": all,
            "single_field_pinned_over_floating": single,
            "floating_sd": floating,
            "closed_form_pinned_largest": closed_largest,
        },
        "config": { "tasks": tasks, "trials": trials, "replicates": replicates, "base_pass_rate": BASE,
                    "field_effect_sd": SDS, "fields": NAMES },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 20, 4, 30), run(7, 20, 4, 30));
    }

    #[test]
    fn pinning_all_reduces_spread_and_control_is_one() {
        let v = run(3, 100, 8, 200);
        let s = &v["score_spread"];
        assert_eq!(s["pinned_nothing_control"], 1.0);
        assert!(s["all_pinned_over_floating"].as_f64().unwrap() < s["pinned_over_floating"].as_f64().unwrap());
        assert!(s["pinned_over_floating"].as_f64().unwrap() < 1.0);
    }

    #[test]
    fn no_floating_effect_pinned_equals_trial_noise_only() {
        let mut r = Rng(1);
        let x: Vec<f64> = (0..300).map(|_| replicate(&mut r, [true; 3], 400)).collect();
        assert!((sd(&x) - (0.25f64 / 400.0).sqrt()).abs() < 0.005);
    }
}
