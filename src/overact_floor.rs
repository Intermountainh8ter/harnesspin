//! SIMULATED over-action floor: responders that wrongly act on tasks that
//! need no action can score below the do-nothing responder on pass^k.

use crate::mutate::Rng;
use crate::pass_k::pass_hat_k;
use serde_json::{json, Value};

const ACTION_P: f64 = 0.8;
const OVERACT: [f64; 6] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5];

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

fn pass_k_at(counts: &[usize], trials: usize, k: usize) -> f64 {
    counts.iter().map(|&c| pass_hat_k(c, trials, k)).sum::<f64>() / counts.len() as f64
}

pub fn run(seed: u64, tasks: usize, trials: usize, vacuous_share: f64) -> Value {
    let mut r = Rng(seed);
    let n_vac = (vacuous_share * tasks as f64).round() as usize;
    let k5 = 5.min(trials);
    let nothing: Vec<usize> = (0..tasks).map(|t| if t < n_vac { trials } else { 0 }).collect();
    let floor = pass_k_at(&nothing, trials, k5);
    let mut models = Vec::new();
    let mut below = 0usize;
    for &q in OVERACT.iter() {
        let counts: Vec<usize> = (0..tasks)
            .map(|t| {
                let p = if t < n_vac { 1.0 - q } else { ACTION_P };
                (0..trials).filter(|_| unit(&mut r) < p).count()
            })
            .collect();
        let v = pass_k_at(&counts, trials, k5);
        let is_below = v < floor;
        below += is_below as usize;
        models.push(json!({
            "overact_prob": q,
            "pass_k_at_k5": v,
            "below_do_nothing_floor": is_below,
        }));
    }
    json!({
        "summary": {
            "share_models_below_do_nothing_floor_k5": below as f64 / OVERACT.len() as f64,
            "do_nothing_pass_k_at_k5": floor,
            "vacuous_tasks": n_vac,
            "action_task_success": ACTION_P,
            "tasks": tasks, "trials": trials,
        },
        "models": models,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 8, 0.3), run(7, 50, 8, 0.3));
    }

    #[test]
    fn floor_is_share_and_overactors_fall_below() {
        let a = run(7, 200, 8, 0.3);
        assert!((a["summary"]["do_nothing_pass_k_at_k5"].as_f64().unwrap() - 0.3).abs() < 1e-9);
        let m = a["models"].as_array().unwrap();
        assert!(!m[0]["below_do_nothing_floor"].as_bool().unwrap());
        assert!(m[5]["below_do_nothing_floor"].as_bool().unwrap());
    }
}
