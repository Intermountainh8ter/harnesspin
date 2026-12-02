use harnesspin::order_flip;

#[test]
fn combined_below_sum_and_control_clean() {
    let v = order_flip::run(7, 10000);
    let f = &v["flag_rate"];
    assert!(f["combined"].as_f64().unwrap() < f["sum_of_single"].as_f64().unwrap());
    assert_eq!(f["control_flags"].as_u64().unwrap(), 0);
}

#[test]
fn deterministic() {
    assert_eq!(order_flip::run(7, 500), order_flip::run(7, 500));
}
