//! SIMULATED random-responder floor: a do-nothing responder passes the
//! unsolvable tasks, a seeded random responder does not share that floor.

use crate::mutate::Rng;
use crate::pass_k::pass_hat_k;
use serde_json::{json, Value};

const ACT_P: f64 = 0.5;
const SOLVE_P: f64 = 0.5;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

fn curve(counts: &[usize], trials: usize) -> Vec<f64> {
    (1..=trials)
        .map(|k| counts.iter().map(|&c| pass_hat_k(c, trials, k)).sum::<f64>() / counts.len() as f64)
        .collect()
}

/// Per-trial pass: unsolvable tasks pass iff the responder does not act;
/// solvable tasks pass iff it acts and succeeds.
fn responder(r: &mut Rng, tasks: usize, trials: usize, n_unsolv: usize, act: f64) -> Value {
    let counts: Vec<usize> = (0..tasks)
        .map(|t| {
            (0..trials)
                .filter(|_| {
                    let acts = unit(r) < act;
                    if t < n_unsolv {
                        !acts
                    } else {
                        acts && unit(r) < SOLVE_P
                    }
                })
                .count()
        })
        .collect();
    let c = curve(&counts, trials);
    json!({ "act_prob": act, "pass_k": c, "pass_k_at_k8": c[7.min(trials - 1)] })
}

pub fn run(seed: u64, tasks: usize, trials: usize, unsolvable_share: f64) -> Value {
    let mut r = Rng(seed);
    let n_unsolv = (unsolvable_share * tasks as f64).round() as usize;
    let nothing = responder(&mut r, tasks, trials, n_unsolv, 0.0);
    let always = responder(&mut r, tasks, trials, n_unsolv, 1.0);
    let random = responder(&mut r, tasks, trials, n_unsolv, ACT_P);
    json!({
        "floor": {
            "do_nothing": nothing,
            "always_act": always,
            "random": random,
            "unsolvable_share": n_unsolv as f64 / tasks as f64,
        },
        "setup": {
            "tasks": tasks, "trials": trials, "unsolvable_tasks": n_unsolv,
            "solvable_task_success": SOLVE_P,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50, 8, 0.38), run(7, 50, 8, 0.38));
    }

    #[test]
    fn do_nothing_equals_share_and_random_is_below() {
        let a = run(7, 200, 8, 0.38);
        let f = &a["floor"];
        assert!((f["do_nothing"]["pass_k_at_k8"].as_f64().unwrap() - 0.38).abs() < 1e-9);
        assert_eq!(f["always_act"]["pass_k_at_k8"].as_f64().unwrap() < 0.01, true);
        assert!(f["random"]["pass_k_at_k8"].as_f64().unwrap() < 0.38);
    }
}
