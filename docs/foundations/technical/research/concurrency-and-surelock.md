# Concurrency and deadlock prevention research

Sources, implications, and separation of observed evidence from proposals for concurrency and deadlock-prevention decisions. Detailed report: [Rust deadlock prevention and Surelock applicability to Auth](concurrency-deadlock-prevention.md); review decisions: [technical research index](README.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Rust deadlock prevention and Surelock

**Sources:** Brooklyn Zelenka *Surelock*; `surelock` 0.3.1 docs.rs; Coffman, Elphick, and Shoshani *System Deadlocks* (1971, via Wikipedia deadlock-prevention summary); *How HappyLock Works* and `happylock` crate; detailed report in [concurrency-deadlock-prevention.md](concurrency-deadlock-prevention.md).

**Observed:** Deadlock requires all four Coffman conditions simultaneously (mutual exclusion, hold-and-wait, no preemption, circular wait); preventing any one prevents deadlocks. Surelock prevents circular wait among its own locks with `LockSet` (same-level locks sorted by a monotonic `LockId`) and `Level<N>`/`LockAfter` type bounds with a move-only `MutexKey` for incremental cross-level acquisition; it supports sync and async locks (`AsyncMutex` with per-task `async_key::run`). Its docs state it only prevents lock-order deadlocks among Surelock locks and cannot see joins, channels, `Condvar`, barriers, or other libraries' locks; mixing sync and async worlds can still deadlock (on `std`, taking an async lock while holding a sync guard panics), and the crate is pre-release. The Auth implementation currently has one `tokio` mutex in the Tauri layer (held across provider/network awaits; serializes all auth commands) and one short-lived `std` mutex in the GReader runtime (map insert/remove/clone only, never held across an await), nested one way only; the coordinator and provider hold no locks, so no circular wait exists. Holding the global auth mutex across network calls blocks other auth commands (including `auth_get_snapshot`) until the request times out — contention, not deadlock.

**Implications:** do not adopt Surelock in Auth now; it solves a lock-ordering problem the code does not have and does not fix the contention issue. Re-evaluate under the triggers in [research decisions](README.md), preferring a single-owner task/message passing before lock-ordering machinery; if adopted later, convert every lock participating in an ordering to Surelock or keep non-Surelock locks outside paths that wait on Surelock locks. The held-across-network-await contention should be handled separately when it matters (narrow lock scope or single-owner task). See [the report](concurrency-deadlock-prevention.md).

## Source links

- https://notes.brooklynzelenka.com/blog/surelock
- https://docs.rs/surelock/latest/surelock/
- https://crates.io/crates/surelock
- https://uobdv.github.io/Design-Verification/Supplementary/System_Deadlocks-Four_necessary_and_sufficient_conditions_for_deadlock.pdf
- https://en.wikipedia.org/wiki/Deadlock_(computer_science)#Prevention
- https://botahamec.dev/blog/how-happylock-works.html
- https://crates.io/crates/happylock
