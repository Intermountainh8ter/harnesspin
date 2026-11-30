//! SIMULATED version-change miss: run pairs whose task version, few-shot setup
//! or max-length setting differs while the headline metric moves by a drawn
//! amount. Compares a metric-only absolute tolerance with the manifest gate.

use crate::mutate::{mutate_field, reference, Rng};
use crate::{verify, Verdict};
use serde_json::{json, Value};

const CLASSES: [(&str, &str); 3] = [
    ("task_version", "task"),
    ("few_shot_setup", "few_shot"),
    ("max_length", "sampling"),
];
const SHIFT_MEAN: f64 = 0.03;
const SHIFT_SD: f64 = 0.04;
const TOLERANCE: f64 = 0.02;

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normal(r: &mut Rng) -> f64 {
    let (u, v) = (unit(r), unit(r));
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

/// Standard normal CDF (Abramowitz-Stegun 7.1.26 erf approximation).
fn phi(x: f64) -> f64 {
    let z = x / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * z.abs());
    let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erf = 1.0 - poly * (-z * z).exp();
    0.5 * (1.0 + if z >= 0.0 { erf } else { -erf })
}

pub fn closed_form_missed() -> f64 {
    phi((TOLERANCE - SHIFT_MEAN) / SHIFT_SD) - phi((-TOLERANCE - SHIFT_MEAN) / SHIFT_SD)
}

fn shift(r: &mut Rng) -> f64 {
    SHIFT_MEAN + SHIFT_SD * normal(r)
}

fn is_diverged(v: &Verdict) -> bool {
    matches!(v, Verdict::DivergedPinned { .. })
}

pub fn run(seed: u64, pairs: usize) -> Value {
    let mut r = Rng(seed);
    let mut by_class = serde_json::Map::new();
    let (mut missed_all, mut flagged_all, mut total) = (0usize, 0usize, 0usize);
    for (name, field) in CLASSES {
        let (mut missed, mut flagged) = (0usize, 0usize);
        for _ in 0..pairs {
            let a = reference(&mut r);
            let b = mutate_field(&a, field, &mut r);
            if is_diverged(&verify(&a, &b)) {
                flagged += 1;
            }
            if shift(&mut r).abs() <= TOLERANCE {
                missed += 1;
            }
        }
        missed_all += missed;
        flagged_all += flagged;
        total += pairs;
        by_class.insert(
            name.to_string(),
            json!({
                "pairs": pairs,
                "missed_share_metric_only": missed as f64 / pairs as f64,
                "manifest_gate_flag_rate": flagged as f64 / pairs as f64,
            }),
        );
    }
    let (mut ctl_flag, mut ctl_miss) = (0usize, 0usize);
    for _ in 0..pairs {
        let a = reference(&mut r);
        if is_diverged(&verify(&a, &a.clone())) {
            ctl_flag += 1;
        }
        if shift(&mut r).abs() <= TOLERANCE {
            ctl_miss += 1;
        }
    }
    json!({
        "gate": {
            "missed_share_metric_only": missed_all as f64 / total as f64,
            "manifest_gate_flag_rate": flagged_all as f64 / total as f64,
            "identical_manifest_control_flag_rate": ctl_flag as f64 / pairs as f64,
            "identical_manifest_control_metric_only_accept_share": ctl_miss as f64 / pairs as f64,
            "closed_form_missed_share": closed_form_missed(),
        },
        "by_class": by_class,
        "config": { "pairs_per_class": pairs, "shift_mean": SHIFT_MEAN, "shift_sd": SHIFT_SD,
                    "metric_only_abs_tolerance": TOLERANCE },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 50), run(7, 50));
    }

    #[test]
    fn closed_form_near_expected() {
        assert!((closed_form_missed() - 0.2957).abs() < 0.001);
    }

    #[test]
    fn gate_flags_all_changes_and_not_control() {
        let v = run(3, 300);
        assert_eq!(v["gate"]["manifest_gate_flag_rate"], 1.0);
        assert_eq!(v["gate"]["identical_manifest_control_flag_rate"], 0.0);
        let m = v["gate"]["missed_share_metric_only"].as_f64().unwrap();
        assert!(m > 0.2 && m < 0.4);
    }
}
