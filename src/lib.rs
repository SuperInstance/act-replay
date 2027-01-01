//! Gate over three caller-supplied replay results.
//!
//! Actuation is allowed only when fact lift, query, and hold all passed.
//! This crate does not lift NMEA, run Prolog, drive pins, or open a serial
//! port. The caller already computed the three checks.
//!
//! ```
//! use act_replay::{decide, Check, Checks, Decision};
//!
//! assert_eq!(
//!     decide(Checks {
//!         lift_ok: true,
//!         query_ok: true,
//!         hold_ok: true,
//!     }),
//!     Decision::Allow
//! );
//!
//! assert_eq!(
//!     decide(Checks {
//!         lift_ok: false,
//!         query_ok: false,
//!         hold_ok: false,
//!     }),
//!     Decision::Refuse {
//!         missing: vec![Check::Lift, Check::Query, Check::Hold],
//!     }
//! );
//! ```

/// Caller-supplied replay results.
///
/// Each field is the caller's statement that that check passed. `false`
/// means the check failed or was not passed. This crate does not recompute
/// the check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Checks {
    /// Fact lift replay passed.
    pub lift_ok: bool,
    /// Query replay passed.
    pub query_ok: bool,
    /// Hold-window replay passed.
    pub hold_ok: bool,
}

/// One of the three checks this gate requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Check {
    /// Fact lift.
    Lift,
    /// Query.
    Query,
    /// Hold window.
    Hold,
}

impl Check {
    /// Stable name used in refusals and docs: `lift`, `query`, or `hold`.
    pub const fn name(self) -> &'static str {
        match self {
            Check::Lift => "lift",
            Check::Query => "query",
            Check::Hold => "hold",
        }
    }
}

impl std::fmt::Display for Check {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// Allow only when every check passed. Otherwise name every failed check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// All three checks passed. The caller may proceed with actuation.
    Allow,
    /// At least one check failed. `missing` names every failed check, in
    /// lift, query, hold order. `missing` is never empty.
    Refuse {
        /// Failed checks, in lift, query, hold order.
        missing: Vec<Check>,
    },
}

impl Decision {
    /// True only for [`Decision::Allow`]. A [`Decision::Refuse`] is never
    /// treated as allow, including a refuse that names one failed check.
    pub const fn allows_actuation(&self) -> bool {
        matches!(self, Decision::Allow)
    }
}

/// Decide whether actuation may proceed from the three caller-supplied checks.
///
/// Returns [`Decision::Allow`] only when `lift_ok`, `query_ok`, and `hold_ok`
/// are all true. Any false field yields [`Decision::Refuse`] naming every
/// failed check. A failed check is never treated as allow.
pub fn decide(checks: Checks) -> Decision {
    let mut missing = Vec::new();
    if !checks.lift_ok {
        missing.push(Check::Lift);
    }
    if !checks.query_ok {
        missing.push(Check::Query);
    }
    if !checks.hold_ok {
        missing.push(Check::Hold);
    }
    if missing.is_empty() {
        Decision::Allow
    } else {
        Decision::Refuse { missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checks(lift_ok: bool, query_ok: bool, hold_ok: bool) -> Checks {
        Checks {
            lift_ok,
            query_ok,
            hold_ok,
        }
    }

    #[test]
    fn all_true_is_allow() {
        let decision = decide(checks(true, true, true));
        assert_eq!(decision, Decision::Allow);
        assert!(decision.allows_actuation());
    }

    #[test]
    fn lift_false_refuses_and_names_lift() {
        let decision = decide(checks(false, true, true));
        assert_eq!(
            decision,
            Decision::Refuse {
                missing: vec![Check::Lift],
            }
        );
        assert!(!decision.allows_actuation());
    }

    #[test]
    fn query_false_refuses_and_names_query() {
        let decision = decide(checks(true, false, true));
        assert_eq!(
            decision,
            Decision::Refuse {
                missing: vec![Check::Query],
            }
        );
        assert!(!decision.allows_actuation());
    }

    #[test]
    fn hold_false_refuses_and_names_hold() {
        let decision = decide(checks(true, true, false));
        assert_eq!(
            decision,
            Decision::Refuse {
                missing: vec![Check::Hold],
            }
        );
        assert!(!decision.allows_actuation());
    }

    #[test]
    fn all_false_names_all_three_misses() {
        let decision = decide(checks(false, false, false));
        assert_eq!(
            decision,
            Decision::Refuse {
                missing: vec![Check::Lift, Check::Query, Check::Hold],
            }
        );
        assert!(!decision.allows_actuation());
    }

    #[test]
    fn two_failures_name_both_misses() {
        assert_eq!(
            decide(checks(false, false, true)),
            Decision::Refuse {
                missing: vec![Check::Lift, Check::Query],
            }
        );
        assert_eq!(
            decide(checks(false, true, false)),
            Decision::Refuse {
                missing: vec![Check::Lift, Check::Hold],
            }
        );
        assert_eq!(
            decide(checks(true, false, false)),
            Decision::Refuse {
                missing: vec![Check::Query, Check::Hold],
            }
        );
    }

    #[test]
    fn a_failed_check_is_never_allow() {
        let cases = [
            checks(false, true, true),
            checks(true, false, true),
            checks(true, true, false),
            checks(false, false, true),
            checks(false, true, false),
            checks(true, false, false),
            checks(false, false, false),
        ];
        for case in cases {
            let decision = decide(case);
            assert_ne!(decision, Decision::Allow);
            assert!(!decision.allows_actuation());
            match decision {
                Decision::Refuse { missing } => assert!(!missing.is_empty()),
                Decision::Allow => panic!("failed check treated as allow: {case:?}"),
            }
        }
    }
}
