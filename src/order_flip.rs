//! SIMULATED paired identical-configuration label runs with independent request-order and
//! cold-cache flip sources: raw flag rate per factor, combined, and a fixed-order warm-cache control.

use crate::mutate::Rng;
use serde_json::{json, Value};

const P_ORDER: f64 = 0.04;
const P_COLD: f64 = 0.045;

fn unit(r: &mut Rng) -> f64 {
    (r.next() >> 11) as f64 / (1u64 << 53) as f64
}

pub fn run(seed: u64, rows: usize) -> Value {
    let mut r = Rng(seed);
    let (mut order, mut cold, mut combined, mut control) = (0usize, 0usize, 0usize, 0usize);
    for _ in 0..rows {
        let o = unit(&mut r) < P_ORDER;
        let c = unit(&mut r) < P_COLD;
        order += o as usize;
        cold += c as usize;
        combined += (o || c) as usize;
        // Control arm: fixed order and warm cache, so both runs return the same label.
        let label = unit(&mut r) < 0.5;
        let (a, b) = (label, label);
        control += (a != b) as usize;
    }
    let n = rows as f64;
    let (ro, rc) = (order as f64 / n, cold as f64 / n);
    json!({
        "config": {"rows": rows, "seed": seed, "p_order": P_ORDER, "p_cold": P_COLD},
        "flag_rate": {
            "order_only": ro,
            "cold_only": rc,
            "combined": combined as f64 / n,
            "sum_of_single": ro + rc,
            "closed_form_combined": 1.0 - (1.0 - P_ORDER) * (1.0 - P_COLD),
            "control_flags": control,
        },
    })
}
