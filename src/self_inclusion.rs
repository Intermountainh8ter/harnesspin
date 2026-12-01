//! SIMULATED few-shot self-inclusion: how often a sampler that does not exclude the
//! document under test puts it in its own demonstrations, and whether pinning the
//! exclusion rule changes the manifest hash.

use crate::mutate::{reference, Rng};
use crate::{canonical_sha256_hex, verify, Verdict};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn rule_hash(rule: &str) -> String {
    Sha256::digest(rule.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Draw `k` distinct indices from `0..pool`, skipping `skip` when given.
fn sample(r: &mut Rng, pool: usize, k: usize, skip: Option<usize>) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(k);
    while out.len() < k {
        let c = r.below(pool as u64) as usize;
        if Some(c) != skip && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

pub fn run(seed: u64, tasks: usize, pool: usize, k: usize) -> Value {
    let mut r = Rng(seed);
    let (mut hit_open, mut hit_excl) = (0usize, 0usize);
    for _ in 0..tasks {
        let doc = r.below(pool as u64) as usize;
        if sample(&mut r, pool, k, None).contains(&doc) {
            hit_open += 1;
        }
        if sample(&mut r, pool, k, Some(doc)).contains(&doc) {
            hit_excl += 1;
        }
    }
    let mut a = reference(&mut Rng(seed));
    let mut b = a.clone();
    a.few_shot.examples_sha256_hex = rule_hash("sampler=uniform;exclude_self=false");
    b.few_shot.examples_sha256_hex = rule_hash("sampler=uniform;exclude_self=true");
    let (ha, hb) = (canonical_sha256_hex(&a), canonical_sha256_hex(&b));
    let verdict = verify(&a, &b);
    let n = tasks as f64;
    json!({
        "config": {"tasks": tasks, "pool": pool, "k": k, "seed": seed},
        "leak": {
            "self_inclusion_fraction": hit_open as f64 / n,
            "exclusion_fraction": hit_excl as f64 / n,
            "closed_form": k as f64 / pool as f64,
        },
        "manifest": {
            "hash_unexcluded": ha,
            "hash_excluded": hb,
            "hashes_differ": ha != hb,
            "verdict_diverged_pinned": matches!(verdict, Verdict::DivergedPinned { .. }),
        },
    })
}
