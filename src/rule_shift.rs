//! SIMULATED harness-rule shift: one seeded set of recorded transcripts
//! re-scored under three toggled harness rules; pass-rate shift per rule
//! in percentage points with task-level bootstrap intervals.

use crate::mutate::Rng;
use serde_json::{json, Value};

fn unit(r: &mut Rng) -> f64 {
    ((r.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

#[derive(Clone, Copy)]
struct Row {
    infra: bool,
    /// first attempt passes when the harness reads the final state
    final_ok: bool,
    /// first attempt passes under the baseline rule (timeout = fail)
    strict_ok: bool,
    /// a retry exists and passes
    retry_ok: bool,
}

fn gen(r: &mut Rng, n: usize) -> Vec<Row> {
    (0..n)
        .map(|_| {
            let u = unit(r);
            let (infra, timeout) = (u < 0.10, (0.10..0.18).contains(&u));
            let final_ok = if infra {
                false
            } else if timeout {
                unit(r) < 0.5
            } else {
                unit(r) < 0.6
            };
            let retried = unit(r) < 0.2;
            let retry_draw = unit(r) < 0.6;
            Row {
                infra,
                final_ok,
                strict_ok: final_ok && !timeout,
                retry_ok: retried && retry_draw,
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Rule {
    Base,
    TimeoutFinal,
    ErrorsExcluded,
    RetryAny,
}

fn rate(rows: &[Row], idx: &[usize], rule: Rule) -> f64 {
    let (mut pass, mut den) = (0usize, 0usize);
    for &i in idx {
        let x = rows[i];
        if matches!(rule, Rule::ErrorsExcluded) && x.infra {
            continue;
        }
        den += 1;
        let first = if matches!(rule, Rule::TimeoutFinal) { x.final_ok } else { x.strict_ok };
        let any = matches!(rule, Rule::RetryAny) && x.retry_ok;
        if first || any {
            pass += 1;
        }
    }
    if den == 0 { 0.0 } else { pass as f64 / den as f64 }
}

fn shift(rows: &[Row], idx: &[usize], rule: Rule) -> f64 {
    100.0 * (rate(rows, idx, rule) - rate(rows, idx, Rule::Base))
}

fn detail(rows: &[Row], r: &mut Rng, boot: usize, rule: Rule) -> Value {
    let n = rows.len();
    let all: Vec<usize> = (0..n).collect();
    let mut s: Vec<f64> = (0..boot)
        .map(|_| {
            let idx: Vec<usize> = (0..n).map(|_| (r.next() % n as u64) as usize).collect();
            shift(rows, &idx, rule)
        })
        .collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lo = s[((boot as f64) * 0.025) as usize];
    let hi = s[(((boot as f64) * 0.975) as usize).min(boot - 1)];
    json!({ "pp": shift(rows, &all, rule), "ci95_low": lo, "ci95_high": hi, "excludes_zero": lo > 0.0 || hi < 0.0 })
}

pub fn run(seed: u64, transcripts: usize, boot: usize) -> Value {
    let mut r = Rng(seed);
    let rows = gen(&mut r, transcripts);
    let all: Vec<usize> = (0..rows.len()).collect();
    let te = detail(&rows, &mut r, boot, Rule::TimeoutFinal);
    let ee = detail(&rows, &mut r, boot, Rule::ErrorsExcluded);
    let ra = detail(&rows, &mut r, boot, Rule::RetryAny);
    json!({
        "shift": {
            "timeout_final_pp": te["pp"], "errors_excluded_pp": ee["pp"], "retry_any_pass_pp": ra["pp"],
            "timeout_final": te, "errors_excluded": ee, "retry_any_pass": ra,
            "all_intervals_exclude_zero": te["excludes_zero"] == true && ee["excludes_zero"] == true && ra["excludes_zero"] == true,
        },
        "baseline_pass_rate": rate(&rows, &all, Rule::Base),
        "config": { "transcripts": transcripts, "boot": boot, "infra_share": 0.10, "timeout_share": 0.08,
                    "timeout_final_ok": 0.5, "normal_pass": 0.6, "retried_share": 0.2, "retry_pass": 0.6 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 100, 20), run(7, 100, 20));
    }

    #[test]
    fn rules_move_in_expected_direction() {
        let rows = gen(&mut Rng(3), 500);
        let idx: Vec<usize> = (0..rows.len()).collect();
        assert!(shift(&rows, &idx, Rule::TimeoutFinal) >= 0.0);
        assert!(shift(&rows, &idx, Rule::ErrorsExcluded) > 0.0);
        assert!(shift(&rows, &idx, Rule::RetryAny) >= 0.0);
        assert_eq!(shift(&rows, &idx, Rule::Base), 0.0);
    }

    #[test]
    fn no_infra_means_no_exclusion_shift() {
        let rows = vec![Row { infra: false, final_ok: true, strict_ok: true, retry_ok: false }; 10];
        let idx: Vec<usize> = (0..10).collect();
        assert_eq!(shift(&rows, &idx, Rule::ErrorsExcluded), 0.0);
    }
}
