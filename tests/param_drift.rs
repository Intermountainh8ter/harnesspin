use harnesspin::param_drift;

#[test]
fn step_limit_drop_near_closed_form() {
    let v = param_drift::run(7, 4000);
    let d = v["score_change"]["step_limit"].as_f64().unwrap();
    assert!((d - param_drift::closed_form_step_limit()).abs() < 0.03);
    assert_eq!(v["score_change"]["no_change_rerun"], 0.0);
}
