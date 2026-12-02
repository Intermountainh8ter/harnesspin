//! SIMULATED paired batch-size-1 versus batched label runs: raw flag rate, the share of raw
//! flags that adjudication confirms as genuine behavioural flips, and a batch-invariant arm.

use crate::mutate::Rng;
use serde_json::{json, Value};

const P_GENUINE: f64 = 0.002;
const P_SPURIOUS: f64 = 0.006;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

pub fn run(seed: u64, rows: usize) -> Value {
    let mut r = Rng(seed);
    let (mut raw, mut genuine, mut invariant_flags) = (0usize, 0usize, 0usize);
    for _ in 0..rows {
        let g = unit(&mut r) < P_GENUINE;
        let s = unit(&mut r) < P_SPURIOUS;
        if g || s {
            raw += 1;
        }
        if g {
            genuine += 1;
        }
        // Batch-invariant arm: both runs return the same labels, so nothing differs.
        let label = unit(&mut r) < 0.5;
        let (one, batched) = (label, label);
        if one != batched {
            invariant_flags += 1;
        }
    }
    let n = rows as f64;
    let share = if raw == 0 { 0.0 } else { genuine as f64 / raw as f64 };
    let genuine_rate = genuine as f64 / n;
    let raw_rate = raw as f64 / n;
    json!({
        "config": {"rows": rows, "seed": seed, "p_genuine": P_GENUINE, "p_spurious": P_SPURIOUS},
        "flip": {
            "raw_flags": raw,
            "genuine_flags": genuine,
            "raw_flag_rate": raw_rate,
            "genuine_flip_rate": genuine_rate,
            "adjudicated_share_of_raw": share,
            "raw_to_genuine_ratio": if genuine == 0 { 0.0 } else { raw_rate / genuine_rate },
            "closed_form_share": P_GENUINE / (P_GENUINE + P_SPURIOUS - P_GENUINE * P_SPURIOUS),
            "invariant_arm_flags": invariant_flags,
        },
    })
}
