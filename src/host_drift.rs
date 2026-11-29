//! SIMULATED host-drift: three-run majority-verdict flip rate between two
//! hosts, with and without pinned image digest, CPU count and host class.

use crate::mutate::Rng;
use serde_json::{json, Value};

const FLAKE: f64 = 0.05;
const REBUILD: f64 = 0.01;
const SUSCEPTIBLE: f64 = 0.05;
const RUNS: usize = 3;
const BOOT: usize = 1000;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

/// Majority verdict (true = pass) of three trials of a task whose true verdict
/// is `truth`, each trial flipped with probability `p`.
fn majority(r: &mut Rng, truth: bool, p: f64) -> bool {
    let wrong = (0..RUNS).filter(|_| unit(r) < p).count();
    if wrong * 2 > RUNS { !truth } else { truth }
}

fn interval(mut v: Vec<f64>) -> [f64; 2] {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    [v[(v.len() as f64 * 0.025) as usize], v[(v.len() as f64 * 0.975) as usize - 1]]
}

fn boot(r: &mut Rng, flips: &[bool]) -> (f64, [f64; 2]) {
    let n = flips.len();
    let rate = flips.iter().filter(|f| **f).count() as f64 / n as f64;
    let reps = (0..BOOT)
        .map(|_| (0..n).filter(|_| flips[(r.next() % n as u64) as usize]).count() as f64 / n as f64)
        .collect();
    (rate, interval(reps))
}

pub fn run(seed: u64, tasks: usize) -> Value {
    let mut r = Rng(seed);
    let (mut unp, mut pin) = (Vec::with_capacity(tasks), Vec::with_capacity(tasks));
    for _ in 0..tasks {
        let truth = unit(&mut r) < 0.5;
        let susceptible = unit(&mut r) < SUSCEPTIBLE;
        let a = majority(&mut r, truth, FLAKE);
        let b_pinned = majority(&mut r, truth, FLAKE);
        // combined per-trial flip probability of flake and rebuild grading change
        let p_unp = if susceptible { FLAKE + REBUILD - 2.0 * FLAKE * REBUILD } else { FLAKE };
        let b_unp = majority(&mut r, truth, p_unp);
        unp.push(a != b_unp);
        pin.push(a != b_pinned);
    }
    let (ru, iu) = boot(&mut r, &unp);
    let (rp, ip) = boot(&mut r, &pin);
    json!({
        "simulated": true,
        "majority_verdict_flip_rate": {
            "unpinned": ru, "pinned": rp,
            "unpinned_ci95": iu, "pinned_ci95": ip,
            "intervals_overlap": iu[0] <= ip[1] && ip[0] <= iu[1],
            "pinned_lower": rp < ru,
        },
        "params": { "tasks": tasks, "runs": RUNS, "flake": FLAKE, "rebuild": REBUILD,
                    "susceptible_share": SUSCEPTIBLE, "bootstrap": BOOT },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 200), run(7, 200));
    }

    #[test]
    fn metric_present_and_interval_ordered() {
        let a = run(7, 200);
        let m = &a["majority_verdict_flip_rate"];
        assert!(m["unpinned"].is_number());
        let ci = m["unpinned_ci95"].as_array().unwrap();
        assert!(ci[0].as_f64().unwrap() <= ci[1].as_f64().unwrap());
    }

    #[test]
    fn zero_flake_means_no_flips() {
        let mut r = Rng(3);
        assert!((0..100).all(|_| majority(&mut r, true, 0.0)));
    }
}
