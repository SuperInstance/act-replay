# act-replay

`act-replay` refuses actuation unless three caller-supplied checks all passed: fact lift, query, and hold. The crate is a gate over replay results the caller already computed.

This crate does not lift NMEA. It does not run Prolog. It does not drive pins. It does not open a serial port.

This is an independent crate. It has no dependencies. The library name is `act_replay`.

## Install

```sh
cargo add act-replay
```

## Level 1 — one gate

```rust
use act_replay::{decide, Checks, Decision};

let decision = decide(Checks {
    lift_ok: true,
    query_ok: true,
    hold_ok: true,
});
assert_eq!(decision, Decision::Allow);
```

`decide` returns `Decision::Allow` only when all three fields are true.

## Level 2 — refuse and name every miss

```rust
use act_replay::{decide, Check, Checks, Decision};

let decision = decide(Checks {
    lift_ok: false,
    query_ok: true,
    hold_ok: false,
});
assert_eq!(
    decision,
    Decision::Refuse {
        missing: vec![Check::Lift, Check::Hold],
    }
);
assert!(!decision.allows_actuation());
```

A failed check is never treated as allow. `Refuse { missing }` names every failed check, in lift, query, hold order. All three false names `lift`, `query`, and `hold`.

| `lift_ok` | `query_ok` | `hold_ok` | Decision |
|---|---|---|---|
| true | true | true | `Allow` |
| false | true | true | `Refuse` naming `lift` |
| true | false | true | `Refuse` naming `query` |
| true | true | false | `Refuse` naming `hold` |
| false | false | false | `Refuse` naming `lift`, `query`, and `hold` |

## Level 3 — caller computes, crate gates

1. Lift facts with the caller's lifter. Record whether that lift passed.
2. Run the caller's query. Record whether that query passed.
3. Check the caller's hold window. Record whether that hold passed.
4. Pass the three booleans to `decide`.
5. Actuate only on `Decision::Allow`. On `Refuse`, keep the named misses.

This crate does not perform those three jobs. A boolean is the caller's statement.

## Level 4 — what Allow does not prove

`Allow` shows that the caller passed `lift_ok`, `query_ok`, and `hold_ok` as true. It does not show that the lift, the query, or the hold actually ran, that the three checks belong to the same tick, or that a pin moved.

The tests cover all-true allow, each single failure, and all-false naming all three misses. A failed check is never treated as allow.

## For agents

1. Call `decide` with the three booleans the caller already computed.
2. Treat only `Decision::Allow` as permission to proceed.
3. On `Refuse`, keep every name in `missing`. Do not drop a miss.
4. Do not lift NMEA, run Prolog, drive pins, or open a serial port from this crate.
5. Read [docs/guide.md](docs/guide.md) for the gate and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
