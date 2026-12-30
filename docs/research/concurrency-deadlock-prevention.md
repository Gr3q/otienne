> **Status:** Research report (2026-12-30) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions and the approved [Auth](../foundations/technical/design/auth.md) / [Backend](../foundations/technical/design/backend.md) docs for canonical behavior.

# Rust deadlock prevention and Surelock applicability to Auth

**Date:** 2026-12-30 · **Scope:** whether a compile-time deadlock-prevention crate such as Surelock should be adopted in the Auth implementation now, and when it would become useful.
**Method:** every external claim below was checked against official docs or source on this date and is labelled **[Fact]**; our design judgment is labelled **[Recommendation]**; items not verified in this repository are labelled **[Unverified]**. Repo grounding: `apps/reader/src-tauri/src/lib.rs`, `apps/reader/core/src/auth_coordinator.rs`, `backends/implementations/greader/auth/src/lib.rs`, `backends/implementations/greader/runtime/src/lib.rs` on the `auth-seam` branch (2026-12-30).

---

## 1. Summary

1. **[Fact]** Deadlock requires all four Coffman conditions at once: mutual exclusion, hold and wait, no preemption, and circular wait. Preventing any one of them prevents deadlocks (Coffman, Elphick, and Shoshani, *System Deadlocks*, 1971; summarized in Wikipedia's deadlock-prevention section and the Surelock post).
2. **[Fact]** Surelock (`surelock` 0.3.1, pre-release) prevents **circular wait among its own locks** using two mechanisms: `LockSet` (atomic acquisition of same-level locks sorted by a monotonic `LockId`) and `Level<N>` + `LockAfter` type bounds with a consumed-and-re-emitted `MutexKey` for incremental cross-level acquisition. It supports sync and async locks; it does **not** see waits on joins, channels, `Condvar`, barriers, or locks from other libraries.
3. **[Fact]** The current Auth implementation has **no lock-order deadlock risk**: the Tauri layer has one `tokio::sync::Mutex<AuthCoordinator<GreaderAuthProvider>>`, the GReader runtime has one `std::sync::Mutex<HashMap<String, Arc<GReaderApi>>>` held only for brief map operations and never across an `.await`, and the coordinator/provider hold no locks. The only lock nesting is one-way (auth mutex → runtime mutex), so no cycle can form.
4. **[Recommendation]** Do not add Surelock now. There is no lock-ordering problem to solve, and adopting a pre-release dependency would add API ceremony and constraints without a current benefit.
5. **[Recommendation]** Revisit when Auth gains two or more locks acquired in one path (or conflicting lock orders / dynamic multi-lock acquisition). Prefer a single-owner task or message passing first; use Surelock (or equivalent) only if multiple locks must remain. The current gap worth addressing separately is **contention** (the global auth mutex is held across network I/O), which Surelock does not fix.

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

## 4. Current Auth lock inventory (observed)

**[Fact] `apps/reader/src-tauri/src/lib.rs`:**

- `type AuthState = Mutex<AuthCoordinator<GreaderAuthProvider>>`, using `tokio::sync::Mutex`; `lock_auth` awaits the guard.
- `app.manage(Mutex::new(AuthCoordinator::new(provider)))` creates the single managed instance.
- Every Tauri auth command (`auth_get_snapshot`, `auth_describe_connection`, `auth_begin`, `auth_submit_credentials`, `auth_submit_redirect_result`, `auth_cancel`, `auth_select_account`, `auth_validate_session`, `auth_sign_out`, `auth_forget_account`) acquires that one guard and holds it for the command, including provider `.await` calls.
- No command acquires another guard while holding it, and commands do not call each other.

**[Fact] `backends/implementations/greader/runtime/src/lib.rs`:**

- `RuntimeInner` has `sessions: Mutex<HashMap<String, Arc<GReaderApi>>>` using `std::sync::Mutex`.
- `login` locks only to insert the new session; the guard drops before returning. `session` locks only to clone the `GReaderApi` and drops the guard. `clear_session` locks to remove the entry, drops the guard, then awaits `api.set_auth_data(...)` outside the lock.
- The runtime never calls back into the auth coordinator or provider.

**[Fact] `apps/reader/core/src/auth_coordinator.rs` and `backends/implementations/greader/auth/src/lib.rs`:**

- Plain structs with `HashMap`/`Vec` fields; no interior locks; state is mutated through `&mut self`.

**Lock graph:** `tokio auth mutex` → `std runtime mutex` (one-way). There is no path from the runtime mutex back to the auth mutex, and no path holds two independent locks. A single held lock cannot form a circular wait between distinct locks. **[Unverified]** No stress or loom-style test was run; the conclusion is from reading the code paths above.

**Separate finding — contention, not deadlock:** the global auth mutex is held across network calls (`probe`, `login`, `validate_session`; the HTTP client sets a 15-second timeout). Any other auth command, including read-only `auth_get_snapshot`, waits on the same mutex until the network call finishes. That is deliberate serialization of auth state under one lock, not a deadlock; Surelock would not change it. If UI stalls from slow servers matter, narrow the locked scope or move state to a single-owner task.

---

## 5. When Surelock would be useful

**[Recommendation]** Re-evaluate adopting Surelock (or a compile-time equivalent) when both of these hold: Auth/runtime state is protected by **multiple locks**, and one path can acquire more than one of them.

Concrete triggers:

- Splitting auth state into per-connection, per-account, or per-attempt locks where an operation acquires one lock and then another.
- Adding a second lock to the auth/Tauri layer, or holding the runtime session lock while acquiring another lock.
- Same-level multi-lock operations (for example, transferring or reconciling state between two accounts) where `LockSet` would fix acquisition order automatically.
- A need for incremental lock acquisition across lock categories (lock config, read an account id, then lock that account) where `Level<N>` + `MutexKey` provides compile-time ordering.
- Multiple async tasks sharing async locks and holding guards across awaits (Surelock's `AsyncMutex` + `async_key::run`), where lock-order cycles become possible.

Not triggers:

- Adding fields, methods, or more state to `AuthCoordinator` while it remains behind the existing single mutex.
- Adding an independent lock that is never held while another lock is held.
- Adding more commands to the single-lock auth layer.

Before reaching for an ordering crate, prefer removing the need for multiple locks: a single-owner task that receives commands over a channel avoids deadlocks by construction and is simpler to reason about. If locks must remain:

- Surelock coordinates only its own locks. If adopted, either convert every lock involved in a possible ordering to Surelock locks or keep non-Surelock locks strictly outside any path that waits on a Surelock lock; the docs' sync/async caveat applies.
- The current Tauri auth state wrapper and runtime session map are the only lock sites; migrating them later is contained and does not require changes to the `AuthProvider` or coordinator traits. **[Unverified]** Effort estimate.
- Do not enable `escape-hatch` in any build that relies on the guarantee.

---

## 6. Sources (checked 2026-12-30 unless noted)

- Brooklyn Zelenka, "Surelock" — https://notes.brooklynzelenka.com/blog/surelock (Coffman conditions, dual-mechanism design, inspiration, escape hatch, no_std)
- Surelock 0.3.1 crate docs — https://docs.rs/surelock/latest/surelock/ (mechanisms, async locks, safety caveats, related work)
- Surelock crate — https://crates.io/crates/surelock
- Coffman, Elphick, and Shoshani, "System Deadlocks" (1971) — https://uobdv.github.io/Design-Verification/Supplementary/System_Deadlocks-Four_necessary_and_sufficient_conditions_for_deadlock.pdf
- Wikipedia, "Deadlock" § Prevention — https://en.wikipedia.org/wiki/Deadlock_(computer_science)#Prevention
- HappyLock "How HappyLock Works" — https://botahamec.dev/blog/how-happylock-works.html
- HappyLock crate — https://crates.io/crates/happylock
- Repo files: `apps/reader/src-tauri/src/lib.rs`, `apps/reader/core/src/auth_coordinator.rs`, `backends/implementations/greader/auth/src/lib.rs`, `backends/implementations/greader/runtime/src/lib.rs` (auth-seam branch, 2026-12-30)
