# act-replay agent contract

## Call

```rust
decide(checks: Checks) -> Decision
```

- `Checks { lift_ok: bool, query_ok: bool, hold_ok: bool }`
- `Decision::Allow`
- `Decision::Refuse { missing: Vec<Check> }`
- `Check` is `Lift`, `Query`, or `Hold`
- `Decision::allows_actuation()` is true only for `Allow`
- `Check::name()` returns `lift`, `query`, or `hold`

The caller already computed the three checks. Pass the booleans. Do not lift NMEA, run Prolog, drive pins, or open a serial port from this crate.

## Success

`Decision::Allow` when `lift_ok`, `query_ok`, and `hold_ok` are all true.

`allows_actuation()` is true only in that case.

## Failure

`Decision::Refuse { missing }` when any check is false.

`missing` names every failed check, in lift, query, hold order. It is never empty on `Refuse`.

| Failed checks | `missing` |
|---|---|
| lift | `[Lift]` |
| query | `[Query]` |
| hold | `[Hold]` |
| lift and query | `[Lift, Query]` |
| lift and hold | `[Lift, Hold]` |
| query and hold | `[Query, Hold]` |
| lift, query, and hold | `[Lift, Query, Hold]` |

A failed check must not be treated as allow. `allows_actuation()` is false on every `Refuse`.

## Invariants

- `Allow` requires all three fields true.
- Any false field yields `Refuse`.
- `Refuse` names every failed check, not only the first.
- `missing` order is lift, then query, then hold.
- A failed check is never `Allow`.
- The crate trusts the three booleans. It does not recompute lift, query, or hold.
- The crate does not lift NMEA, run Prolog, drive pins, or open a serial port.
- `unsafe_code` is forbidden. The crate uses only `std`.

## Out of scope

NMEA lift, Prolog query, hold-window replay, pin I/O, serial ports, naming why a neighbor check failed, proving that the three booleans came from the same tick, and any claim that `Allow` is a safety certificate.

## Does not prove

`Allow` does not prove that fact lift, the query, or the hold actually ran.

`Allow` does not prove that the three checks belong to the same sentence, tick, or actuator.

`Allow` does not prove that a pin moved, that a serial port stayed closed, or that actuation is safe.

A `Refuse` names which caller-supplied checks were false. It does not name why those neighbor checks failed.
