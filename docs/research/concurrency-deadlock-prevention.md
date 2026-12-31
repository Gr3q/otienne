> **Status:** Research report (2026-12-30) — cited evidence and proposals, not approved design direction. See [README](README.md) for review decisions and the approved [Auth](../foundations/technical/design/auth.md) / [Backend](../foundations/technical/design/backend.md) docs for canonical behavior.

# Rust deadlock prevention and Surelock applicability to Auth

**Date:** 2026-12-30 · **Scope:** whether a compile-time deadlock-prevention crate such as Surelock should be adopted in the Auth implementation now, and when it would become useful.
**Method:** every external claim below was checked against official docs or source on this date and is labelled **[Fact]**; our design judgment is labelled **[Recommendation]**; items not verified in this repository are labelled **[Unverified]**. Repo grounding updated 2026-12-31 on the `local-auth` branch (including auth persistence and local-auth changes): `apps/reader/src-tauri/src/lib.rs`, `apps/reader/core/src/auth_coordinator.rs`, `apps/reader/core/src/storage/`, `backends/implementations/greader/{auth,runtime}/src/lib.rs`, `backends/implementations/local/auth/src/{lib,store}.rs`.

---

## 1. Summary

1. **[Fact]** Deadlock requires all four Coffman conditions at once: mutual exclusion, hold and wait, no preemption, and circular wait. Preventing any one of them prevents deadlocks (Coffman, Elphick, and Shoshani, *System Deadlocks*, 1971; summarized in Wikipedia's deadlock-prevention section and the Surelock post).
2. **[Fact]** Surelock (`surelock` 0.3.1, pre-release) prevents **circular wait among its own locks** using two mechanisms: `LockSet` (atomic acquisition of same-level locks sorted by a monotonic `LockId`) and `Level<N>` + `LockAfter` type bounds with a consumed-and-re-emitted `MutexKey` for incremental cross-level acquisition. It supports sync and async locks; it does **not** see waits on joins, channels, `Condvar`, barriers, or locks from other libraries.
3. **[Fact]** The current Auth implementation has **no lock-order deadlock risk**: the Tauri layer has one `tokio::sync::Mutex<Arc<AuthCoordinator>>` guarding the coordinator and its registered providers, and several leaf locks run underneath it — `SqliteAppStorage`'s `std::sync::Mutex<()>`, secret-store mutexes (session, keyring, fallback platform state), and the GReader runtime's `std::sync::Mutex<HashMap<String, SessionEntry>>`. Local-auth uses per-call SQLite without an in-process lock. These nested locks are acquired one way and never call back to the auth mutex; no cycle can form. A self-deadlock in a test fake (the provider fake locking the same test mutex twice while recording removal) was test-only and was fixed.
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

- `type AuthState = Arc<Mutex<AuthCoordinator>>` using `tokio::sync::Mutex`; `lock_auth` awaits the guard. `app.manage(Arc::new(Mutex::new(coordinator)))` creates the single managed instance.
- Every Tauri auth and preference command (`auth_get_snapshot`, `auth_describe_connection`, `auth_begin`, `auth_submit_credentials`, `auth_submit_redirect_result`, `auth_cancel`, `auth_select_account`, `auth_validate_session`, `auth_sign_out`, `auth_forget_account`, `preferences_get`, `preferences_set_preference`) acquires that one guard and holds it for the command, including provider `.await` calls and synchronous storage/secret-store calls.
- Startup restore and the app resume/focus cleanup retry also acquire that guard. No command acquires another Tauri lock while holding it, and commands do not call each other.

**[Fact] `apps/reader/core/src/storage/`:**

- `SqliteAppStorage` has `lock: std::sync::Mutex<()>`; every `AppStorage` operation acquires it, opens the metadata/account SQLite connection, and performs synchronous SQLite work (including migrations and snapshot creation). It is called from `AuthCoordinator` while the auth mutex is held and never calls back into the coordinator or a provider.
- `SessionSecretStore` has a `std::sync::Mutex<HashMap<...>>` around its in-memory secrets.
- `KeyringSecretStore` has a `std::sync::Mutex<()>` serializing keyring operations.
- `FallbackSecretStore` has `platform: std::sync::Mutex<PlatformState>`, held only while resolving/probing the platform store or choosing a cleanup target; the guard is dropped before calling a `KeyringSecretStore`. The fallback can therefore nest platform selection → keyring lock, but not the reverse.
- `MemoryAppStorage` is test-only.

**[Fact] `backends/implementations/greader/runtime/src/lib.rs`:**

- `RuntimeInner` has `sessions: Mutex<HashMap<String, SessionEntry>>` using `std::sync::Mutex`. Login/import/session lookup lock only for brief map operations; `clear_session` removes the entry inside a scoped lock and awaits `set_auth_data` outside it. The runtime never calls back into the auth coordinator or provider.

**[Fact] `backends/implementations/local/auth/`:**

- `LocalAuthProvider` holds `HashSet`/`HashMap` fields with no interior locks; coordinator ownership serializes it.
- `SessionStore` has no in-process mutex: each operation opens/migrates `local/auth.db` through `open_sqlite_connection` and `migrate_database` with SQLite busy timeouts and WAL. It runs under the auth mutex and never calls back into the coordinator/provider.

**[Fact] `apps/reader/core/src/auth_coordinator.rs` and the provider structs:**

- Plain structs with `HashMap`/`Vec` fields; no interior locks; state is mutated through `&mut self`. Test fakes use a `std::sync::Mutex` to share state between the coordinator and assertions (see `auth_coordinator/tests.rs`); the 2026-12-31 test hang came from a fake locking the same mutex twice in one expression, not from production lock ordering.

**Lock graph:** `tokio auth mutex` → `{SqliteAppStorage std mutex, secret-store std mutexes, GReader runtime sessions std mutex, per-call local-auth SQLite}`. All nested locks are leaves acquired one way; no path acquires the auth mutex or another upstream lock while holding one. A single held lock cannot form a circular wait between distinct locks. **[Unverified]** No stress or loom-style test was run; the conclusion is from reading the code paths above.

**Separate finding — contention, not deadlock:** the global auth mutex is held across network calls (`probe`, `login`, `validate_session`; the HTTP client sets a 15-second timeout) and synchronous SQLite/keyring work. Any other auth command, including read-only `auth_get_snapshot` and preference access, waits on the same mutex until the operation finishes. That is deliberate serialization of auth state under one lock, not a deadlock; Surelock would not change it. If UI stalls from slow servers or growing local storage/secret-store work matter, narrow the locked scope or move state to a single-owner task. Future backend/extension work must not acquire the auth mutex from inside another lock or hold it across long-running backend sync without revisiting this.

## 5. When Surelock would be useful

**[Recommendation]** Re-evaluate adopting Surelock (or a compile-time equivalent) when both of these hold: Auth/runtime state is protected by **multiple locks**, and one path can acquire more than one of them.

Concrete triggers:

- Splitting auth state into per-connection, per-account, or per-attempt locks where an operation acquires one lock and then another.
- Adding a second lock to the auth/Tauri layer, or holding the runtime session lock while acquiring another lock.
- Same-level multi-lock operations (for example, transferring or reconciling state between two accounts) where `LockSet` would fix acquisition order automatically.
- A need for incremental lock acquisition across lock categories (lock config, read an account id, then lock that account) where `Level<N>` + `MutexKey` provides compile-time ordering.
- Multiple async tasks sharing async locks and holding guards across awaits (Surelock's `AsyncMutex` + `async_key::run`), where lock-order cycles become possible.
- Adding backend-adapter or extension-auth concurrency (for example shared session/redirect state, background refresh tasks, or per-account locks alongside the auth mutex) that acquires more than one lock in one path.

Not triggers:

- Adding fields, methods, or more state to `AuthCoordinator` while it remains behind the existing single mutex.
- Adding an independent lock that is never held while another lock is held.
- Adding more commands to the single-lock auth layer.

Before reaching for an ordering crate, prefer removing the need for multiple locks: a single-owner task that receives commands over a channel avoids deadlocks by construction and is simpler to reason about. If locks must remain:

- Surelock coordinates only its own locks. If adopted, either convert every lock involved in a possible ordering to Surelock locks or keep non-Surelock locks strictly outside any path that waits on a Surelock lock; the docs' sync/async caveat applies.
- The current lock sites are the Tauri auth state wrapper, app storage, secret stores, GReader runtime session map, and per-call local-auth SQLite; migrating them later is contained and does not require changes to the `AuthProvider` or coordinator traits. **[Unverified]** Effort estimate.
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
- Repo files (refreshed 2026-12-31 on `local-auth`): `apps/reader/src-tauri/src/lib.rs`, `apps/reader/core/src/auth_coordinator.rs`, `apps/reader/core/src/storage/`, `backends/implementations/greader/auth/src/lib.rs`, `backends/implementations/greader/runtime/src/lib.rs`, `backends/implementations/local/auth/src/{lib,store}.rs`
