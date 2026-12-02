use harnesspin::batch_flip;

#[test]
fn share_near_closed_form_and_invariant_arm_clean() {
    let v = batch_flip::run(7, 10000);
    let s = v["flip"]["adjudicated_share_of_raw"].as_f64().unwrap();
    assert!(s > 0.1 && s < 0.4);
    assert_eq!(v["flip"]["invariant_arm_flags"].as_u64().unwrap(), 0);
    assert!(v["flip"]["raw_flag_rate"].as_f64().unwrap() > v["flip"]["genuine_flip_rate"].as_f64().unwrap());
}

#[test]
fn deterministic() {
    assert_eq!(batch_flip::run(7, 500), batch_flip::run(7, 500));
}
