use harnesspin::scaffold_knob;

#[test]
fn shift_visible_in_pass_rate_not_flips() {
    let v = scaffold_knob::run(5, 1000, 60);
    let s = &v["scaffold_change"];
    assert!(s["mean_pass_rate_shift"].as_f64().unwrap() > 0.01);
    assert!((s["flip_share_ratio"].as_f64().unwrap() - 1.0).abs() < 0.15);
}
