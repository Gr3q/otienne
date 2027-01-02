> **Status:** Research report (2026-12-30) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior; implementation lock inventory and decisions live in [apps/reader/README.md](../../../../apps/reader/README.md).

# Rust deadlock prevention and Surelock applicability to Auth

**Date:** 2026-12-30 · **Scope:** whether a compile-time deadlock-prevention crate such as Surelock is useful for protecting shared auth state, and when it becomes useful.
**Method:** every external claim below was checked against official docs or source on this date and is labelled **[Fact]**; design judgment is labelled **[Recommendation]**; unverified items are labelled **[Unverified]**.

---

## 1. Summary

1. **[Fact]** Deadlock requires all four Coffman conditions at once: mutual exclusion, hold and wait, no preemption, and circular wait. Preventing any one of them prevents deadlocks (Coffman, Elphick, and Shoshani, *System Deadlocks*, 1971; summarized in Wikipedia's deadlock-prevention section and the Surelock post).
2. **[Fact]** Surelock (`surelock` 0.3.1, pre-release) prevents **circular wait among its own locks** using two mechanisms: `LockSet` (atomic acquisition of same-level locks sorted by a monotonic `LockId`) and `Level<N>` + `LockAfter` type bounds with a consumed-and-re-emitted `MutexKey` for incremental cross-level acquisition. It supports sync and async locks; it does **not** see waits on joins, channels, `Condvar`, barriers, or locks from other libraries.
3. **[Recommendation]** A shared lock held across one-way nested leaf locks does not by itself form a lock-order cycle; contention from holding a global lock across network I/O is a separate issue that Surelock does not address.
4. **[Recommendation]** Revisit Surelock when shared state is protected by two or more locks acquired in one path (or conflicting lock orders / dynamic multi-lock acquisition). Prefer a single-owner task or message passing first; use Surelock (or equivalent) only if multiple locks must remain.

---

## 2. Coffman conditions and the theory

**[Fact]** Coffman, Elphick, and Shoshani's *System Deadlocks* (1971) identifies four necessary conditions for deadlock; preventing any one prevents all deadlocks:

| Condition | Meaning | Can we remove it? |
| --- | --- | --- |
| Mutual exclusion | A resource is held exclusively | No — that is the purpose of a mutex |
| Hold and wait | A thread holds one lock while waiting for another | Yes, by acquiring all locks at once |
| No preemption | Locks cannot be forcibly taken away | Not practical; introduces other failure modes |
| Circular wait | A cycle exists in the wait-for graph | Yes, by enforcing a global lock order |

**[Fact]** Surelock's post and crate docs cite Coffman et al. as the grounding and target circular wait, claiming: "Break any one of these, and deadlocks become impossible" / "If your code compiles, it doesn't deadlock" (for lock-order deadlocks among its own locks; see caveats in §3).

---

## 3. Surelock: what it does and what it does not do

**[Fact]** Checked against the Surelock post (planted 7 April 2026, tended 21 November 2026) and `docs.rs/surelock` 0.3.1 documentation on 2026-12-30.

### Mechanisms

- **`LockSet`** — for locks at the same level: sorts locks by a monotonic `LockId` assigned at creation time; acquiring a set is atomic. Two threads requesting the same locks in any order acquire in the same order.
- **Levels (`Level<N>` + `LockAfter`)** — for locks at different levels: a move-only `MutexKey` is consumed by each `lock()` and re-emitted at the new level; the type checker rejects taking a lower level after a higher one. Locks are ordered by `(Level, LockId)`, a strict total order.
- **Backends** — `Mutex` and `RwLock` are generic over a raw-mutex backend: std by default; `no_std` via `lock_api` (`spin`, `parking_lot`, others); targets without native CAS via `portable-atomic`/`critical-section` features.
- **Async** — with the `async` feature and a backend feature (`async-lock`, `tokio`, or `embassy-sync`), `AsyncMutex` and `AsyncRwLock` use the same levels, `LockSet`s, and compile-time order checks. An async key belongs to a task (`async_key::run`); fork with `key.join`/`key.join_all`. Keys and guards are `Send`.

### Caveats and limits

- **[Fact] Only lock-order deadlocks among Surelock locks are prevented.** The docs explicitly say the guarantee cannot see joins, channels, `Condvar`, barriers, or locks from other libraries; holding a Surelock guard across such a wait can still deadlock.
- **[Fact] Mixing sync and async worlds.** Taking an async lock while holding a sync lock can deadlock; on `std` any async lock attempt panics while the thread holds a sync guard. A sync lock section inside async work is fine as long as it does not wait on an async lock while holding the sync guard.
- **[Fact] Async roots.** One async root per task (`async_key::run`); running an async root inside another root's work panics on `std`. Awaiting a detached task or blocking on another root while holding async locks is a "foreign wait" and can deadlock. Dropping a lock future in `select!` or a timeout releases what it took but drops its key (`AsyncKey::lock_until` races without losing the key).
- **[Fact] Escape hatch.** The `escape-hatch` feature exposes `Mutex::unchecked_lock()`, which bypasses all ordering; Cargo feature unification means any crate enabling the feature makes it callable everywhere.
- **[Fact] No poisoning.** After a panic in a critical section, the next holder sees the data as the panic left it; poisoning is opt-in via `Poisonable`.
- **[Fact] Pre-release.** The author labels Surelock 0.3.1 pre-release with possible rough edges. A custom `LockId` counter is 64-bit on default features and falls back to 32-bit on `no_std` without `atomic-u64`.

### Alternatives noted

- **[Fact] `happylock`** — capability-token `ThreadKey` + sorted `LockCollection`; prevents hold-and-wait by requiring all locks acquired at once; sorts by memory address and uses `unsafe` to maintain address stability. Its author's post names the same four conditions.
- **[Fact] `lock_tree`** (Google Fuchsia) — compile-time lock ordering via a `LockAfter` trait with a DAG; Surelock deliberately uses a strict total order instead.
- **[Recommendation] Single-owner task / actor** — move auth state into one task that owns it and processes messages; removes shared locks entirely rather than ordering them.

---

## 4. When Surelock would be useful

**[Recommendation]** Re-evaluate adopting Surelock (or a compile-time equivalent) when both of these hold: shared state is protected by **multiple locks**, and one path can acquire more than one of them.

Concrete triggers:

- Splitting shared state into per-connection, per-account, or per-attempt locks where an operation acquires one lock and then another.
- Adding a second lock to a layer that already holds one, or holding one subsystem's lock while acquiring another's.
- Same-level multi-lock operations (for example, transferring or reconciling state between two accounts) where `LockSet` would fix acquisition order automatically.
- A need for incremental lock acquisition across lock categories (lock config, read an account id, then lock that account) where `Level<N>` + `MutexKey` provides compile-time ordering.
- Multiple async tasks sharing async locks and holding guards across awaits (Surelock's `AsyncMutex` + `async_key::run`), where lock-order cycles become possible.
- Adding backend-adapter or extension-auth concurrency (for example shared session/redirect state, background refresh tasks, or per-account locks alongside an auth mutex) that acquires more than one lock in one path.

Not triggers:

- Adding fields, methods, or more state while all access remains behind one existing mutex.
- Adding an independent lock that is never held while another lock is held.
- Adding more commands to a single-lock layer.

Before reaching for an ordering crate, prefer removing the need for multiple locks: a single-owner task that receives commands over a channel avoids deadlocks by construction and is simpler to reason about. If locks must remain:

- Surelock coordinates only its own locks. If adopted, either convert every lock involved in a possible ordering to Surelock locks or keep non-Surelock locks strictly outside any path that waits on a Surelock lock; the docs' sync/async caveat applies.
- Do not enable `escape-hatch` in any build that relies on the guarantee.

---

## 5. Sources (checked 2026-12-30 unless noted)

- Brooklyn Zelenka, "Surelock" — https://notes.brooklynzelenka.com/blog/surelock (Coffman conditions, dual-mechanism design, inspiration, escape hatch, no_std)
- Surelock 0.3.1 crate docs — https://docs.rs/surelock/latest/surelock/ (mechanisms, async locks, safety caveats, related work)
- Surelock crate — https://crates.io/crates/surelock
- Coffman, Elphick, and Shoshani, "System Deadlocks" (1971) — https://uobdv.github.io/Design-Verification/Supplementary/System_Deadlocks-Four_necessary_and_sufficient_conditions_for_deadlock.pdf
- Wikipedia, "Deadlock" § Prevention — https://en.wikipedia.org/wiki/Deadlock_(computer_science)#Prevention
- HappyLock "How HappyLock Works" — https://botahamec.dev/blog/how-happylock-works.html
- HappyLock crate — https://crates.io/crates/happylock
