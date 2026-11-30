//! SIMULATED knob coverage: single-knob harness changes drawn from a fixed
//! 16-knob inventory, 9 of which map to a pinned RunManifest field. The
//! manifest gate is compared with a shuffled-manifest random-flag baseline
//! that flags at the same overall rate regardless of knob.

use crate::mutate::{mutate_field, reference, Rng};
use crate::{verify, Verdict};
use serde_json::{json, Value};

/// (knob, manifest field it maps to, if any)
pub const KNOBS: [(&str, Option<&str>); 16] = [
    ("harness_version", Some("harness")),
    ("task_config", Some("task")),
    ("model_revision", Some("model")),
    ("chat_template", Some("chat_template")),
    ("temperature", Some("sampling")),
    ("max_tokens", Some("sampling")),
    ("n_shots", Some("few_shot")),
    ("few_shot_examples", Some("few_shot")),
    ("metrics_requested", Some("metrics")),
    ("max_turns", None),
    ("timeout", None),
    ("tool_set", None),
    ("locale", None),
    ("retry_count", None),
    ("output_truncation", None),
    ("env_var", None),
];

pub fn mapped_count() -> usize {
    KNOBS.iter().filter(|k| k.1.is_some()).count()
}

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn flagged(a: &crate::RunManifest, b: &crate::RunManifest) -> bool {
    matches!(verify(a, b), Verdict::DivergedPinned { .. })
}

pub fn run(seed: u64, changes: usize) -> Value {
    let mut r = Rng(seed);
    let (mut n_map, mut n_unmap, mut f_map, mut f_unmap) = (0usize, 0usize, 0usize, 0usize);
    let mut per_knob: Vec<(usize, usize)> = vec![(0, 0); KNOBS.len()];
    let mut ctl_flagged = 0usize;
    let mut outcomes: Vec<(bool, bool)> = Vec::with_capacity(changes);
    for _ in 0..changes {
        let i = r.below(KNOBS.len() as u64) as usize;
        let a = reference(&mut r);
        let (observed, mapped) = match KNOBS[i].1 {
            Some(f) => (mutate_field(&a, f, &mut r), true),
            // an unmapped knob changes the run but not any pinned field
            None => (a.clone(), false),
        };
        let f = flagged(&a, &observed);
        if flagged(&a, &a.clone()) {
            ctl_flagged += 1;
        }
        per_knob[i].0 += 1;
        per_knob[i].1 += f as usize;
        if mapped {
            n_map += 1;
            f_map += f as usize;
        } else {
            n_unmap += 1;
            f_unmap += f as usize;
        }
        outcomes.push((mapped, f));
    }
    let total_flag = f_map + f_unmap;
    let rate = |a: usize, b: usize| if b == 0 { 0.0 } else { a as f64 / b as f64 };
    let overall = rate(total_flag, changes);

    // shuffled-manifest baseline: flag independently at the overall rate
    let (mut bm, mut bu) = (0usize, 0usize);
    for &(mapped, _) in &outcomes {
        if unit(&mut r) < overall {
            if mapped { bm += 1 } else { bu += 1 }
        }
    }
    let knobs: Vec<Value> = KNOBS
        .iter()
        .zip(&per_knob)
        .map(|(k, c)| json!({"knob": k.0, "mapped": k.1.is_some(), "changes": c.0, "flagged": c.1, "flag_rate": rate(c.1, c.0)}))
        .collect();
    json!({
        "pin_check": {
            "flag_rate_overall": overall,
            "flag_rate_mapped": rate(f_map, n_map),
            "flag_rate_unmapped": rate(f_unmap, n_unmap),
            "unseen_share": rate(n_unmap, changes),
            "identical_control_flag_rate": rate(ctl_flagged, changes),
            "closed_form_overall": mapped_count() as f64 / KNOBS.len() as f64,
        },
        "shuffled_baseline": {
            "flag_rate_mapped": rate(bm, n_map),
            "flag_rate_unmapped": rate(bu, n_unmap),
        },
        "per_knob": knobs,
        "config": {"changes": changes, "knobs": KNOBS.len(), "mapped_knobs": mapped_count(),
                   "changes_mapped": n_map, "changes_unmapped": n_unmap},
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
    fn inventory_is_nine_of_sixteen() {
        assert_eq!(KNOBS.len(), 16);
        assert_eq!(mapped_count(), 9);
    }

    #[test]
    fn mapped_flagged_unmapped_not() {
        let v = run(3, 800);
        assert_eq!(v["pin_check"]["flag_rate_mapped"], 1.0);
        assert_eq!(v["pin_check"]["flag_rate_unmapped"], 0.0);
        assert_eq!(v["pin_check"]["identical_control_flag_rate"], 0.0);
    }
}
