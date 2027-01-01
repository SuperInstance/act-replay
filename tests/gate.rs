use act_replay::{decide, Check, Checks, Decision};

fn checks(lift_ok: bool, query_ok: bool, hold_ok: bool) -> Checks {
    Checks {
        lift_ok,
        query_ok,
        hold_ok,
    }
}

#[test]
fn all_true_allow() {
    assert_eq!(decide(checks(true, true, true)), Decision::Allow);
}

#[test]
fn each_single_failure_refuses_and_names_that_check() {
    assert_eq!(
        decide(checks(false, true, true)),
        Decision::Refuse {
            missing: vec![Check::Lift],
        }
    );
    assert_eq!(
        decide(checks(true, false, true)),
        Decision::Refuse {
            missing: vec![Check::Query],
        }
    );
    assert_eq!(
        decide(checks(true, true, false)),
        Decision::Refuse {
            missing: vec![Check::Hold],
        }
    );
}

#[test]
fn all_false_names_all_three_misses() {
    let decision = decide(checks(false, false, false));
    match decision {
        Decision::Refuse { missing } => {
            assert_eq!(missing, vec![Check::Lift, Check::Query, Check::Hold]);
            assert_eq!(
                missing.iter().map(|check| check.name()).collect::<Vec<_>>(),
                vec!["lift", "query", "hold"]
            );
        }
        Decision::Allow => panic!("all-false checks must not allow"),
    }
}

#[test]
fn refuse_is_not_allow() {
    for case in [
        checks(false, true, true),
        checks(true, false, true),
        checks(true, true, false),
        checks(false, false, false),
    ] {
        let decision = decide(case);
        assert!(!decision.allows_actuation());
        assert_ne!(decision, Decision::Allow);
    }
}
