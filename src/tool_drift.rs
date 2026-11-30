//! SIMULATED tool-set drift: single tool-set changes (add, remove, rename,
//! reorder, re-describe) drawn uniformly. Only add and remove alter the
//! pinned task field; the other three leave every pinned field unchanged.

use crate::mutate::{mutate_field, reference, Rng};
use crate::{verify, Verdict};
use serde_json::{json, Value};

/// (change kind, alters a pinned manifest field)
pub const KINDS: [(&str, bool); 5] = [
    ("add", true),
    ("remove", true),
    ("rename", false),
    ("reorder", false),
    ("re_describe", false),
];

fn flagged(a: &crate::RunManifest, b: &crate::RunManifest) -> bool {
    matches!(verify(a, b), Verdict::DivergedPinned { .. })
}

pub fn closed_form_undetected() -> f64 {
    KINDS.iter().filter(|k| !k.1).count() as f64 / KINDS.len() as f64
}

pub fn run(seed: u64, changes: usize) -> Value {
    let mut r = Rng(seed);
    let mut per: Vec<(usize, usize)> = vec![(0, 0); KINDS.len()];
    let mut ctl = 0usize;
    for _ in 0..changes {
        let i = r.below(KINDS.len() as u64) as usize;
        let a = reference(&mut r);
        let observed = if KINDS[i].1 { mutate_field(&a, "task", &mut r) } else { a.clone() };
        per[i].0 += 1;
        per[i].1 += flagged(&a, &observed) as usize;
        if flagged(&a, &a.clone()) {
            ctl += 1;
        }
    }
    let rate = |a: usize, b: usize| if b == 0 { 0.0 } else { a as f64 / b as f64 };
    let flagged_n: usize = per.iter().map(|p| p.1).sum();
    let kinds: Vec<Value> = KINDS
        .iter()
        .zip(&per)
        .map(|(k, c)| json!({"kind": k.0, "alters_pinned_field": k.1, "changes": c.0, "flagged": c.1, "flag_rate": rate(c.1, c.0)}))
        .collect();
    json!({
        "summary": {
            "tool_change_undetected_rate": 1.0 - rate(flagged_n, changes),
            "flag_rate_overall": rate(flagged_n, changes),
            "identical_control_flag_rate": rate(ctl, changes),
            "closed_form_undetected": closed_form_undetected(),
        },
        "per_kind": kinds,
        "config": {"changes": changes, "kinds": KINDS.len()},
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
    fn closed_form_is_three_fifths() {
        assert!((closed_form_undetected() - 0.6).abs() < 1e-12);
    }

    #[test]
    fn only_add_remove_flagged() {
        let v = run(3, 1000);
        for k in v["per_kind"].as_array().unwrap() {
            let want = if k["alters_pinned_field"] == true { 1.0 } else { 0.0 };
            assert_eq!(k["flag_rate"], want);
        }
        assert_eq!(v["summary"]["identical_control_flag_rate"], 0.0);
    }
}
