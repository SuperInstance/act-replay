# act-replay guide

## Why the gate is a separate job

A marine caller may lift integer facts, answer a closed query, and check a hold window before it actuates. Those three jobs already live in other crates. The missing piece is the refusal that sits between them: actuation stays refused unless all three caller-supplied checks passed.

`act-replay` is that gate. It reads three booleans. It does not lift NMEA, run Prolog, drive pins, or open a serial port.

## The call

```rust
decide(checks) -> Decision
```

`Checks` has three fields:

| Field | Meaning when true | Meaning when false |
|---|---|---|
| `lift_ok` | the caller reports that fact lift passed | fact lift did not pass |
| `query_ok` | the caller reports that the query passed | the query did not pass |
| `hold_ok` | the caller reports that the hold window passed | the hold window did not pass |

`Decision` is one of:

- `Allow` — all three fields were true
- `Refuse { missing }` — one or more fields were false; `missing` names every failed check

`missing` uses `Check::Lift`, `Check::Query`, and `Check::Hold`. Display names are `lift`, `query`, and `hold`. Order is always lift, then query, then hold.

## Allow

`Allow` requires every field true:

```rust
use act_replay::{decide, Checks, Decision};

assert_eq!(
    decide(Checks {
        lift_ok: true,
        query_ok: true,
        hold_ok: true,
    }),
    Decision::Allow
);
```

`Decision::allows_actuation()` is true only for `Allow`.

## Refuse

Any false field refuses. The refuse names every miss, not only the first.

```rust
use act_replay::{decide, Check, Checks, Decision};

assert_eq!(
    decide(Checks {
        lift_ok: false,
        query_ok: true,
        hold_ok: true,
    }),
    Decision::Refuse {
        missing: vec![Check::Lift],
    }
);

assert_eq!(
    decide(Checks {
        lift_ok: false,
        query_ok: false,
        hold_ok: false,
    }),
    Decision::Refuse {
        missing: vec![Check::Lift, Check::Query, Check::Hold],
    }
);
```

A failed check is never treated as allow. Two failures name both misses. All three failures name all three misses.

| Checks | `missing` |
|---|---|
| lift false, others true | `[Lift]` |
| query false, others true | `[Query]` |
| hold false, others true | `[Hold]` |
| lift and query false | `[Lift, Query]` |
| lift and hold false | `[Lift, Hold]` |
| query and hold false | `[Query, Hold]` |
| all false | `[Lift, Query, Hold]` |

## What the caller still owns

The caller computes the three checks. Typical neighbors, which this crate does not depend on:

1. A fact lifter such as `nmea-lift` records whether the sentence lifted.
2. A query engine such as `closed-kb` records whether the query passed.
3. A hold checker such as `clock-step` records whether the hold window passed.

Pass those three results as booleans. On `Refuse`, do not actuate. On `Allow`, this crate still has not moved a pin.

## What this crate cannot see

A `true` field is the caller's statement. The crate cannot tell a real replay from a caller that set the bit without running the check. It cannot tell that the three checks came from the same tick, the same sentence, or the same actuator. It cannot name why a lift, query, or hold failed. Those refusals stay with the caller and with the crates that own those jobs.
