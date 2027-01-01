# Concurrency and deadlock prevention research

Sources, implications, and separation of observed evidence from proposals for concurrency and deadlock-prevention decisions. Detailed report: [Rust deadlock prevention and Surelock applicability to Auth](concurrency-deadlock-prevention.md); implementation lock inventory and decisions live in [apps/reader/README.md](../../../../apps/reader/README.md). All URLs used across sections are consolidated at [Source links](#source-links).

## Rust deadlock prevention and Surelock

**Sources:** Brooklyn Zelenka *Surelock*; `surelock` 0.3.1 docs.rs; Coffman, Elphick, and Shoshani *System Deadlocks* (1971, via Wikipedia deadlock-prevention summary); *How HappyLock Works* and `happylock` crate; detailed report in [concurrency-deadlock-prevention.md](concurrency-deadlock-prevention.md).

**Observed:** Deadlock requires all four Coffman conditions simultaneously (mutual exclusion, hold-and-wait, no preemption, circular wait); preventing any one prevents deadlocks. Surelock prevents circular wait among its own locks with `LockSet` (same-level locks sorted by a monotonic `LockId`) and `Level<N>`/`LockAfter` type bounds with a move-only `MutexKey` for incremental cross-level acquisition; it supports sync and async locks (`AsyncMutex` with per-task `async_key::run`). Its docs state it only prevents lock-order deadlocks among Surelock locks and cannot see joins, channels, `Condvar`, barriers, or other libraries' locks; mixing sync and async worlds can still deadlock (on `std`, taking an async lock while holding a sync guard panics), and the crate is pre-release.

**Implications:** Surelock is worth considering only when shared state has multiple locks acquired in one path (or conflicting lock orders/dynamic multi-lock acquisition), and it does not address contention from holding a global lock across network I/O. Prefer a single-owner task/message passing before lock-ordering machinery; if adopted later, convert every lock participating in an ordering to Surelock or keep non-Surelock locks outside paths that wait on Surelock locks. See [the report](concurrency-deadlock-prevention.md).

## Source links

- https://notes.brooklynzelenka.com/blog/surelock
- https://docs.rs/surelock/latest/surelock/
- https://crates.io/crates/surelock
- https://uobdv.github.io/Design-Verification/Supplementary/System_Deadlocks-Four_necessary_and_sufficient_conditions_for_deadlock.pdf
- https://en.wikipedia.org/wiki/Deadlock_(computer_science)#Prevention
- https://botahamec.dev/blog/how-happylock-works.html
- https://crates.io/crates/happylock
