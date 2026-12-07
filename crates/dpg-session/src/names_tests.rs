use super::*;

#[test]
fn every_pulse_goes_there_and_back() {
    for value in NoteValue::ALL {
        assert_eq!(NoteValue::from(PulseName::from(value)), value);
    }
}

#[test]
fn every_subdivision_goes_there_and_back() {
    for value in Subdivision::ALL {
        assert_eq!(Subdivision::from(SubdivisionName::from(value)), value);
    }
}

#[test]
fn names_read_like_the_menus() {
    let json = |v| serde_json::to_string(&v).unwrap();
    assert_eq!(json(PulseName::DottedEighth), "\"8.\"");
    assert_eq!(json(PulseName::EighthTriplet), "\"8t\"");
    assert_eq!(
        serde_json::to_string(&SubdivisionName::Triplet).unwrap(),
        "\"8t\""
    );
    assert_eq!(
        serde_json::to_string(&FeelName::HalfTime).unwrap(),
        "\"half\""
    );
    assert_eq!(
        serde_json::to_string(&InstrumentName::HiHat).unwrap(),
        "\"hiHat\""
    );
    assert_eq!(
        serde_json::to_string(&CrashName::Never).unwrap(),
        "\"never\""
    );
    assert_eq!(
        serde_json::to_string(&CrashName::Every(4)).unwrap(),
        r#"{"every":4}"#
    );
}

#[test]
fn every_crash_rule_goes_there_and_back() {
    for rule in [CrashRule::Never, CrashRule::Once, CrashRule::Every(8)] {
        assert_eq!(CrashRule::from(CrashName::from(rule)), rule);
    }
}

#[test]
fn the_count_and_konnakol_go_as_names_not_letters() {
    let json = |v| serde_json::to_string(&v).unwrap();
    assert_eq!(json(CountName::Beat(3)), r#"{"beat":3}"#);
    assert_eq!(json(CountName::And), "\"and\"");
    assert_eq!(serde_json::to_string(&SyllableName::Ki).unwrap(), "\"ki\"");
}
