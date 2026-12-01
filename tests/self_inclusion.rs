use harnesspin::self_inclusion;

#[test]
fn leak_near_closed_form_and_exclusion_zero() {
    let v = self_inclusion::run(7, 2000, 200, 5);
    let f = v["leak"]["self_inclusion_fraction"].as_f64().unwrap();
    assert!((f - 0.025).abs() < 0.02);
    assert_eq!(v["leak"]["exclusion_fraction"].as_f64().unwrap(), 0.0);
    assert!(v["manifest"]["hashes_differ"].as_bool().unwrap());
    assert!(v["manifest"]["verdict_diverged_pinned"].as_bool().unwrap());
}
