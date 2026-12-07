use crate::test_util::session;

#[test]
fn the_snapshot_reads_as_the_ui_expects() {
    let (session, _engine) = session(1);
    let json = serde_json::to_value(session.snapshot()).unwrap();
    assert_eq!(json["hiHat"]["pulse"], "8");
    assert_eq!(json["snare"]["feel"], "basic");
    assert_eq!(json["ticksPerBar"], 48);
    assert_eq!(json["crash"], "once");
    assert_eq!(json["snare"]["ghostRandom"]["on"], false);
    let first = &json["notation"]["bars"][0][0];
    assert_eq!(first["events"][0]["label"], "8");
    assert_eq!(first["tuplet"], serde_json::Value::Null);
    assert_eq!(json["limits"]["ghostLevels"], 4);
}
