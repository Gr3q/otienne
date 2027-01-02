> **Status:** Research report (2026-12-29) — cited evidence and proposals, not approved design direction. See [README](README.md) for the research index and the approved [Auth](../design/auth.md) / [Backend](../design/backend.md) docs for canonical behavior; implementation decisions live in [apps/reader/README.md](../../../../apps/reader/README.md). Where a proposal conflicts with approved docs, the docs win.

# Credential storage, saved multi-account switching, and local device unlock

Research report for CalmColumn (Tauri 2 desktop + mobile, Rust core, client-only SvelteKit UI). Scope: where backend credentials/session material live per saved account, how account switching works without re-entering credentials, and how a local device gate (biometric/passcode) relates to backend auth. Backend auth itself (GReader API-password credentials, session lifecycle) is governed by `docs/foundations/technical/design/auth.md` and is deliberately kept separate here: **backend credentials are what we store; the device gate is only how/when the app may use them.**

Written 2026-12-29. All external claims below were checked against official docs or source on this date unless explicitly marked **[UNVERIFIED]**. Fetched versions: Tauri plugins-workspace v2 branch, keyring 4.2.0 / keyring-core ecosystem (wiki documents 5.0+ direction), argon2 0.6.0, chacha20poly1305 0.11.0, zeroize 1.9.2, secrecy 0.10.3, rusqlite 0.44.0, androidx security-crypto 1.1.0.

---

## 1. Summary (observed facts → headline conclusions)

1. **There is no official Tauri "keyring" plugin.** The official plugins-workspace ships `stronghold` (encrypted snapshot file, all 5 platforms) and `biometric` (Android + iOS, macOS Touch ID since 2.5.0) but nothing that wraps OS credential stores. OS-keychain access from Tauri means either the Rust `keyring`/`keyring-core` crates used directly from the Rust core (recommended), or a third-party community plugin (all small, single-maintainer projects — listed with status flags).
2. **Every major platform has an OS secret store that a Tauri Rust core can reach**: macOS Keychain, iOS Keychain ("protected data" store in keyring terms), Windows Credential Manager (DPAPI-backed), Android Keystore + encrypted preferences, and on Linux the Secret Service (GNOME Keyring/KWallet) or kernel keyutils.
3. **Linux is the honest weak spot**: Secret Service needs a session daemon + unlocked collection (absent/broken on headless or minimal setups); kernel keyutils never persists across reboots and expires after a few days by default. A designed fallback is mandatory, not an edge case.
4. **Biometrics authenticate a person to a device; they are not secrets and must never be treated as credential substitutes.** The correct pattern on both platforms is biometric-gated *crypto keys* (Android Keystore `setUserAuthenticationRequired`, iOS `kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly` + access-control flags), with device-PIN/passcode fallback built into the platform prompts.
5. **Tauri's own persistence options are unsuitable for secrets**: `tauri-plugin-store` writes pretty-printed plaintext JSON (verified in source); `tauri-plugin-stronghold` is a real encrypted vault but requires the vault password to come from somewhere (frontend prompt or OS store) and the upstream Stronghold engine's maintenance signal is mixed.
6. **Exploration — recommended shape:** saved-account *metadata* in the ordinary local database; secrets (per account: API password and/or session tokens) as individual entries in the OS secure store via `keyring-core` + per-platform store crates from the Rust core; optional biometric device gate as a UX gate over an OS-bound key, never as the secret itself; explicit, user-chosen fallback on Linux/unsupported setups (refuse to save, or passphrase-derived vault).

---

## 2. OS secure stores — what each protects, per platform

### 2.1 macOS — Keychain Services

- Two stores reachable from Rust ([apple-native-keyring-store docs](https://docs.rs/apple-native-keyring-store/latest/apple_native_keyring_store/)): the **legacy keychain** (available to all apps) and the **"protected data" store** (sandboxed apps, macOS 10.15+). Tauri apps on macOS are typically not sandboxed → legacy keychain is the practical target.
- Accessibility is chosen per item via `kSecAttrAccessible` ([Restricting keychain item accessibility](https://developer.apple.com/documentation/security/keychain_services/keychain_items/restricting_keychain_item_accessibility)): readable only while unlocked (`…WhenUnlocked…`), and `…ThisDeviceOnly` variants never migrate to a new device from a backup ([kSecAttrAccessibleWhenUnlockedThisDeviceOnly](https://developer.apple.com/documentation/security/ksecattraccessiblewhenunlockedthisdeviceonly)).
- Items are included in backups unless `ThisDeviceOnly`; non-`ThisDeviceOnly` items in iCloud backups are re-encrypted with Apple-managed keys (Apple Platform Security; see also [Keychain data protection](https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web)). macOS items are protected by keychain class keys, not generically by Secure Enclave (Apple DTS, [forums thread 682480](https://developer.apple.com/forums/thread/682480)).
- Protects against: other local users, other apps (keychain ACLs), unlocked-disk theft (when unlocked-only class chosen). Does not protect against: malware running *as the user* while unlocked.

### 2.2 iOS — Keychain / protected data

- One secure store: the protected-data store; items live in app access groups ([apple-native-keyring-store docs](https://docs.rs/apple-native-keyring-store/latest/apple_native_keyring_store/)).
- Same accessibility classes as macOS ([item attribute keys and values](https://developer.apple.com/documentation/security/item-attribute-keys-and-values)). Key behaviors verified in [SecItem.h](https://github.com/apple-oss-distributions/Security/blob/main/keychain/headers/SecItem.h) and [Apple Platform Security](https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web):
  - `kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly`: requires a device passcode; **disabling the passcode deletes these items**; never migrates to a new device.
  - `…ThisDeviceOnly` classes are restored only to the same device; a new-phone restore silently drops them → user must sign in again. This is the recommended class for auth tokens ([MASTG guidance](https://mas.owasp.org/MASTG-KNOW-0057) recommends `kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly` + `SecAccessControlCreateFlags.biometryCurrentSet` for local-auth secrets).
- Biometric gate is enforced by the OS at item-read or key-use time (Secure Enclave / LocalAuthentication), not by app logic — see §7.

### 2.3 Windows — Credential Manager + DPAPI (+ Windows Hello)

- Microsoft's current guidance ranks the options ([Handling Passwords](https://learn.microsoft.com/en-us/windows/win32/secbp/handling-passwords)): eliminate passwords (Windows Hello/passkeys) → **Credential Manager** (`CredWrite`/`CredRead`, encrypted with the user's logon session key) → **DPAPI** (`CryptProtectData`) for local secret blobs.
- `CryptProtectData` ties decryption to the same user logon (+ same machine, barring roaming profiles); `CRYPTPROTECT_LOCAL_MACHINE` scope must be avoided for user secrets ([CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)). `CredWrite` attaches credentials to the user's logon session ([CredWriteW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew)).
- Caveat: DPAPI data can become unrecoverable if the user's password is reset by an administrator without a DPAPI backup key ([Microsoft example doc](https://learn.microsoft.com/en-us/windows/win32/seccrypto/example-c-program-using-cryptprotectdata)) → treat store errors as "please sign in again", never as data loss of reader content.
- Protects against: other local users, other user-context processes. Same unlocked-user-malware limitation as elsewhere. Windows Hello adds a hardware-bound user-presence gate but is not required for storing credentials.

### 2.4 Linux — Secret Service / GNOME Keyring / KWallet / kernel keyutils

- **Secret Service D-Bus API** (implemented by gnome-keyring, KWallet, oo7): per-collection encryption, login collection auto-unlocked at graphical login via PAM (ArchWiki: [GNOME/Keyring](https://wiki.archlinux.org/title/GNOME/Keyring)).
- Failure modes that are *normal Linux configurations*, documented across [git-credential-manager's headless doc](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/secretservice-headless.md) and [docker secrets-engine issue #56](https://github.com/docker/secrets-engine/issues/56): no daemon installed; daemon running but no `default`/`login` collection; collection locked with no prompter (headless); no session bus in SSH/containers. Result: writes/reads fail at runtime.
- **Kernel keyutils** (`linux-keyutils-keyring-store` 1.0.0, [docs](https://docs.rs/linux-keyutils-keyring-store/latest/linux_keyutils_keyring_store/)): always available (it's in the kernel), but "completely in-memory and will not persist across reboots"; the user persistent keyring expires after a few days by default (`proc/sys/kernel/keys/persistent_keyring_expiry`). The crate itself says to treat it as "a secure cache" and plan for entries to vanish.
- Threat model note: keyutils keys live in kernel memory tied to the user session — no at-rest protection once the session is compromised, and no durability. Secret Service gives at-rest encryption tied to the login password but depends on desktop infrastructure.

### 2.5 Android — Keystore (+ Keystore-backed preference stores)

- The platform direction since Jetpack `security-crypto` 1.1.0 deprecated **all** its APIs (`EncryptedSharedPreferences`, `MasterKey`, …) in the stable 1.1.0 release (July 2025) is: use the **Android Keystore directly** ([Android cryptography guide](https://developer.android.com/privacy-and-security/cryptography), [EncryptedSharedPreferences deprecation](https://developer.android.com/reference/androidx/security/crypto/EncryptedSharedPreferences); OWASP MASTG notes EncryptedSharedPreferences "should not be treated as a long term storage strategy" — [MASTG-BEST-0050](https://mas.owasp.org/MASTG/best-practices/MASTG-BEST-0050/)).
- `android-native-keyring-store` 2.0.0 ([docs](https://docs.rs/android-native-keyring-store/latest/android_native_keyring_store/)) implements keyring-compatible storage using SharedPreferences files with a **dedicated Android Keystore entry per named store** — i.e., the modern pattern, in Rust, without the deprecated Jetpack layer.
- Keystore protects key material (hardware-backed where available); the encrypted blobs live in app-private storage. Auto Backup caveat applies to any keystore-wrapped file: exclude it from backup rules or restores fail (the key won't come back) — warning verified on the EncryptedSharedPreferences page and applicable generally.

### 2.6 Cross-cutting threat-model distinctions

Distilled from the above sources plus OWASP MASVS ([MASWE-0001 mitigations](https://mas.owasp.org/MASWE/MASVS-STORAGE/MASWE-0001): "Use Platform Keystores"; MSTG-STORAGE-1/2/8/10 table in [MASVS v1.4 storage requirements](https://github.com/OWASP/masvs/blob/v1.4.0/Document/0x07-V2-Data_Storage_and_Privacy_requirements.md)):

| Attacker / event | OS store (typical config) | Plaintext file in app dir |
| --- | --- | --- |
| Other local user / other app | Blocked | Blocked only by file permissions |
| Device theft, powered off / locked | Blocked (unlocked-only classes) | Blocked only by full-disk encryption |
| Unlocked-device malware running as the user | **Not blocked** | **Not blocked** |
| Cloud/device backup extraction | `ThisDeviceOnly`: not restored cross-device | Present (depends on backup rules) |
| Reinstall / account removal | Entries deletable by app | Deleted with app data |

The honest statement: OS stores defend the *at-rest* and *cross-app/cross-user* cases; nothing defends against hostile code running in the user's own unlocked session. Tauri's webview adds one more consideration (any secret passed to the frontend is exposed to webview-level leaks); keeping vault logic in the Rust core reduces that surface to command results.

---

## 3. Tauri 2 plugin ecosystem and Rust crates (verified status)

### 3.1 Official Tauri plugins (plugins-workspace v2)

| Plugin | Platforms (per official docs/README) | Role for us | Status/notes |
| --- | --- | --- | --- |
| [stronghold](https://tauri.app/plugin/stronghold/) 2.4.0 | Windows/Linux/macOS/Android/iOS, all "full" ([Cargo.toml](https://docs.rs/crate/tauri-plugin-stronghold/latest/source/Cargo.toml.orig)) | Encrypted vault file (`.hold` snapshot), Argon2-derived 32-byte key required | Official, actively versioned; wraps `iota_stronghold` 2.x. Password must be supplied (frontend prompt or stored key); docs show argon2 hashing with a salt file. Known upstream build quirk (scrypt opt-level note). Stronghold engine maintenance signal is mixed (RUSTSEC-2025-0014 advisory noise re `humantime` dep; engine 2.0.1 releases continue) — treat as "usable, but we own the password problem". |
| [biometric](https://tauri.app/plugin/biometric/) 2.5.0 (Oct 2026) | Android ✓, iOS ✓ (no biometric cryptography), macOS ✓ (Touch ID via LocalAuthentication, added 2.5.0); Linux/Windows ✗ ([README](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/biometric/README.md)) | Device-unlock prompt UI; Android-only `biometricCipher` (encrypt/decrypt with a biometric-protected key), gated behind `biometric:allow-biometric-cipher` permission | Official. Rust ≥1.94. `allowDeviceCredential` option enables PIN fallback. Good fit for the *device gate*; not a storage mechanism. |
| [store](https://tauri.app/plugin/store/) 2.x | all 5 | ❌ never for secrets | Verified from [source](https://raw.githubusercontent.com/tauri-apps/plugins-workspace/v2/plugins/store/src/lib.rs): default serialization is `serde_json::to_vec_pretty` → plaintext JSON on disk. |
| sql | all 5 | General DB (unencrypted) | Fine for account metadata; not for secrets. |

### 3.2 Community Tauri keyring plugins (all [UNVERIFIED at depth] — listed for completeness, flagged by maintenance risk)

| Plugin | What it claims | Flags |
| --- | --- | --- |
| [`tauri-plugin-keyring` (HuakunShen)](https://crates.io/crates/tauri-plugin-keyring) 0.1.0, ~2 years old | Thin wrapper over the old `keyring` v1 API | Pre-keyring-4 architecture; stale; single maintainer. |
| [`tauri-plugin-keyring` (charlesportwoodii)](https://github.com/charlesportwoodii/tauri-plugin-keyring) | Tauri v2 plugin over `keyring-core`; README claims "hardware-backed"/"Secure Enclave support" | **Marketing claims not verified against source**; single maintainer; audit anything before trusting. |
| [`tauri-plugin-keyring-store` (s00d)](https://github.com/s00d/tauri-plugin-keyring-store) 0.3.2 | Stronghold-shaped API over `keyring-core`, no snapshot file | Single maintainer; recent (2026); promising shape, unproven. |
| [`tauri-plugin-secure-storage`](https://crates.io/crates/tauri-plugin-secure-storage) 1.5.0 / [`tauri-plugin-secure-keystore`](https://crates.io/crates/tauri-plugin-secure-keystore) 0.0.2 | System-keyring wrapper / encrypted KV w/ optional biometric lock | Early/experimental versions. |

None of these is needed if the Rust core talks to the keyring crates directly — which fits CalmColumn's architecture better anyway (auth and storage belong in Rust core crates without Tauri types; the Tauri layer stays a thin bridge).

### 3.3 Rust crates (versions verified on docs.rs/crates.io today)

- **keyring 4.2.0** ([docs](https://docs.rs/keyring/latest/keyring/), MIT OR Apache-2.0, edition 2024, MSRV 1.88). Two modes: `v1` (default; simple Entry API — macOS Keychain / Windows Credential Manager / *nix Secret Service via zbus; **no mobile**) and `cli` (demo glue). The crate docs explicitly say application authors who need other platforms or more control should **link `keyring-core` plus chosen store crates** instead:
  - [`apple-native-keyring-store`](https://docs.rs/apple-native-keyring-store/latest/apple_native_keyring_store/) 1.0.3 — `keychain` feature (macOS legacy keychain), `protected` feature (macOS sandboxed + **iOS** protected-data store).
  - [`windows-native-keyring-store`](https://docs.rs/keyring/latest/keyring/index.html) — Credential Manager.
  - [`zbus-secret-service-keyring-store`](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) (pure-Rust async D-Bus) or `dbus-secret-service-keyring-store` — Secret Service; `linux-keyutils-keyring-store` 1.0.0 — kernel keyutils.
  - [`android-native-keyring-store`](https://docs.rs/android-native-keyring-store/latest/android_native_keyring_store/) 2.0.0 — SharedPreferences + Keystore, named stores, takes an owned `AndroidContext`.
  - Also available: `secret-file-keyring-store` (encrypted portable file, designed for Flatpak), `db-keystore` (Turso-encrypted SQLite). The [keyring wiki](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) (updated Dec 2026, describing 5.0+) documents `use_preferred_store_as_default` / `AutoEntry` patterns; keyring 4.2 already ships the store-crates architecture.
- **argon2 0.6.0** ([RustCrypto](https://docs.rs/crate/argon2/latest), 2026-08-27) — Argon2id KDF for passphrase-derived vault keys.
- **chacha20poly1305 0.11.0** ([RustCrypto AEADs](https://docs.rs/crate/chacha20poly1305/latest), RFC 8439, NCC-audited) — AEAD for any file-based fallback vault. (XChaCha20Poly1305 variant available for random nonces.)
- **zeroize 1.9.2** ([docs](https://docs.rs/crate/zeroize/latest)) — guaranteed-not-optimized-away memory clearing; **secrecy 0.10.3** ([docs](https://docs.rs/crate/secrecy/latest)) — `Secret<T>` wrappers that redact `Debug` and zeroize on drop. Both are the standard answers to OWASP MASVS MSTG-STORAGE-3/10 (no secrets in logs; clear memory promptly).
- **rusqlite 0.44.0** — SQLCipher available via `bundled-sqlcipher` / `bundled-sqlcipher-vendored-openssl` / `sqlcipher` features ([feature list](https://docs.rs/crate/rusqlite/latest/features)). Relevant only if we ever decide reader-state DB needs at-rest encryption; account *metadata* (server URL, username, labels, last-used) is not secret and OWASP guidance explicitly prefers minimizing what is sensitive rather than encrypting everything.

### 3.4 Backend credential shapes (grounding from FreshRSS/GReader)

- FreshRSS official docs: the API password is a *separate, less-privileged password* set in Profile ([Mobile access docs](https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html)); `POST /accounts/ClientLogin` with Email+Passwd returns `Auth=<user>/<hash>` ([GReader API docs](https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html)). From [greader.php source](https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php): the auth value is derived from the API-password hash + salt → **effectively a long-lived bearer token, no expiry**, valid until the API password changes.
- Consequence for storage design: per saved account there are up to two secret classes — (a) the **API password** (replayable credential, needed to re-authenticate if a token is rejected) and (b) the **Auth/write tokens** (bearer material, cacheable). Both belong in the vault and must be cleared on sign-out/remove-account. Passkeys/WebAuthn are irrelevant here: the GReader API has no such flow, and even where a backend supports Redirect/SSO sign-in, the *result* stored locally is still session/token material — passkeys never replace stored backend credentials unless the backend itself issues them.

---

## 4. Threat model for CalmColumn's local vault

**What we protect:** per-account API passwords and session tokens (full read/write access to the reader backend, including marking, starring, feed management), for all saved accounts, on a device that may be shared (desktop) or stolen (mobile).

**Ranked attacker capabilities:**

1. **Physical access to locked device / powered-off device** — mitigated by OS store classes (unlocked-only, passcode-set) and full-disk encryption.
2. **Other local users / other apps on the same machine** — mitigated by OS store isolation (keychain ACLs, Credential Manager per-user, Keystore per-app, Secret Service per-user).
3. **Backup extraction / device migration** — mitigated by `ThisDeviceOnly` classes and Android backup-rule hygiene; consequence is benign (re-sign-in), never data corruption.
4. **Malware in the user's own unlocked session** — *not mitigated by anything here*; OS vendors' guidance accepts this boundary. Our duties: minimize lifetime in memory (zeroize), never log secrets (redaction via `secrecy` types), never pass secrets through the webview more than necessary, keep vault ops in Rust-core commands.
5. **CalmColumn bugs leaking secrets** (crash logs, error strings embedding credentials, future telemetry) — process mitigations: secrets typed as `Secret<…>` end-to-end, deny-by-default redaction, no debug prints of auth structs.

**Explicit non-goals:** protecting reader *content* caches at rest (out of scope; ordinary app data), defending against root/kernel attackers, hiding *which servers* the user has accounts on (metadata stays in the plain DB; if that is deemed sensitive later, revisit).

---

## 5. Biometric and device-unlock platform mechanisms (verified)

**Principle (observed across Apple/Google/OWASP guidance):** biometrics are a *user-presence check performed by the OS*; the secret never is the fingerprint. The gate is enforced by making the vault key usable only after OS-level user authentication.

- **iOS/macOS:** LocalAuthentication `LAContext` — `.deviceOwnerAuthenticationWithBiometrics` (biometry only) vs `.deviceOwnerAuthentication` (biometry **with automatic passcode fallback**) ([LAPolicy docs](https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthentication)); system handles failed-attempt lockouts with escalating delays ([deviceOwnerAuthenticationWithBiometrics discussion](https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthenticationwithbiometrics)). Combined with keychain access control (`biometryCurrentSet`, `WhenPasscodeSetThisDeviceOnly`), the *item itself* is unreadable until the OS prompt succeeds ([MASTG-KNOW-0057](https://mas.owasp.org/MASTG-KNOW-0057)).
- **Android:** `BiometricPrompt` + `BiometricManager.canAuthenticate(BIOMETRIC_STRONG | DEVICE_CREDENTIAL)` ([BiometricPrompt](https://developer.android.com/reference/androidx/biometric/BiometricPrompt), [Authenticators](https://developer.android.com/reference/androidx/biometric/BiometricManager.Authenticators): `BIOMETRIC_STRONG` = Class 3). Auth-bound keys: `setUserAuthenticationRequired(true)`; by default keys are **irreversibly invalidated when biometrics are enrolled/removed** ([KeyGenParameterSpec.Builder](https://developer.android.com/reference/android/security/keystore/KeyGenParameterSpec.Builder)) — OWASP calls keeping this default a best practice ([MASTG-BEST-0037](https://mas.owasp.org/MASTG/best-practices/MASTG-BEST-0037)).
- **Tauri plugin mapping:** `tauri-plugin-biometric` exposes `checkStatus`, `authenticate` (with `allowDeviceCredential`), and Android-only `biometricCipher` (needs explicit permission) — enough to build the gate UX on all mobile platforms; desktop macOS gets Touch ID via 2.5.0; **Windows/Linux have no official biometric path** → desktop gate = OS session itself (already authenticated user), i.e., the vault is protected by the OS store, no second prompt.

Implementation design consequences, fallback options, recommendations, and open questions live in [apps/reader/README.md](../../../../apps/reader/README.md#credential-storage-and-device-unlock-notes).

---

## 6. Sources (all fetched 2026-12-29 unless noted)

**Tauri**
- Plugins overview + compatibility tables: https://tauri.app/plugin/ , http://v2.tauri.app/plugin/
- Stronghold: https://tauri.app/plugin/stronghold/ ; crate 2.4.0 metadata: https://docs.rs/crate/tauri-plugin-stronghold/latest/source/Cargo.toml.orig ; crate: https://crates.io/crates/tauri-plugin-stronghold
- Biometric: https://tauri.app/plugin/biometric/ ; README (platform table incl. macOS): https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/biometric/README.md ; release notes 2.5.0 (biometricCipher, macOS Touch ID): https://tauri.app/release/biometric/all-versions
- Store (plaintext JSON verified in source): https://tauri.app/plugin/store/ and https://raw.githubusercontent.com/tauri-apps/plugins-workspace/v2/plugins/store/src/lib.rs
- plugins-workspace repo README: https://github.com/tauri-apps/plugins-workspace

**Rust crates**
- keyring 4.2.0: https://docs.rs/keyring/latest/keyring/ ; v1 module (platform set): https://docs.rs/keyring/latest/keyring/v1/index.html ; features: https://docs.rs/crate/keyring/latest/features ; wiki (store crates, 5.0 direction): https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate
- apple-native-keyring-store 1.0.3: https://docs.rs/apple-native-keyring-store/latest/apple_native_keyring_store/
- android-native-keyring-store 2.0.0: https://docs.rs/android-native-keyring-store/latest/android_native_keyring_store/
- linux-keyutils-keyring-store 1.0.0 (non-persistence): https://docs.rs/linux-keyutils-keyring-store/latest/linux_keyutils_keyring_store/
- argon2 0.6.0: https://docs.rs/crate/argon2/latest ; chacha20poly1305 0.11.0: https://docs.rs/crate/chacha20poly1305/latest ; zeroize 1.9.2: https://docs.rs/crate/zeroize/latest ; secrecy 0.10.3: https://docs.rs/crate/secrecy/latest
- rusqlite 0.44.0 SQLCipher features: https://docs.rs/crate/rusqlite/latest/features

**Platform secure-storage docs**
- Apple: accessibility guide https://developer.apple.com/documentation/security/keychain_services/keychain_items/restricting_keychain_item_accessibility ; WhenUnlockedThisDeviceOnly https://developer.apple.com/documentation/security/ksecattraccessiblewhenunlockedthisdeviceonly ; attribute keys https://developer.apple.com/documentation/security/item-attribute-keys-and-values ; SecItem.h https://github.com/apple-oss-distributions/Security/blob/main/keychain/headers/SecItem.h ; Keychain data protection https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web ; DTS thread https://developer.apple.com/forums/thread/682480
- Apple LocalAuthentication: https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthentication ; https://developer.apple.com/documentation/localauthentication/lapolicy/deviceownerauthenticationwithbiometrics ; guide https://developer.apple.com/documentation/localauthentication/logging-a-user-into-your-app-with-face-id-or-touch-id
- Windows: Handling Passwords https://learn.microsoft.com/en-us/windows/win32/secbp/handling-passwords ; CryptProtectData https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata ; CredWriteW https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew ; DPAPI-reset caveat https://learn.microsoft.com/en-us/windows/win32/seccrypto/example-c-program-using-cryptprotectdata ; scope explainer (Old New Thing) https://devblogs.microsoft.com/oldnewthing/20240327-00?p=109580
- Android: cryptography guide (security-crypto deprecation) https://developer.android.com/privacy-and-security/cryptography ; EncryptedSharedPreferences deprecated https://developer.android.com/reference/androidx/security/crypto/EncryptedSharedPreferences ; security releases https://developer.android.com/jetpack/androidx/releases/security ; BiometricPrompt https://developer.android.com/reference/androidx/biometric/BiometricPrompt ; Authenticators https://developer.android.com/reference/androidx/biometric/BiometricManager.Authenticators ; KeyGenParameterSpec.Builder (invalidation) https://developer.android.com/reference/android/security/keystore/KeyGenParameterSpec.Builder ; biometric-auth guide https://developer.android.com/identity/sign-in/biometric-auth

**Standards / best practice**
- OWASP Password Storage Cheat Sheet (Argon2id params, PBKDF2, hashing-vs-encryption, pepper): https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
- NIST SP 800-63B-4 (via OWASP reference): https://pages.nist.gov/800-63-4/sp800-63b.html#passwordver
- OWASP MASTG: keychain local-auth pattern https://mas.owasp.org/MASTG-KNOW-0057 ; Android encrypted prefs best practice https://mas.owasp.org/MASTG/best-practices/MASTG-BEST-0050/ ; biometric key invalidation https://mas.owasp.org/MASTG/best-practices/MASTG-BEST-0037 ; unencrypted-storage risk MASWE-0001 https://mas.owasp.org/MASWE/MASVS-STORAGE/MASWE-0001 ; MASVS v1.4 storage requirements https://github.com/OWASP/masvs/blob/v1.4.0/Document/0x07-V2-Data_Storage_and_Privacy_requirements.md ; iOS shared-keychain best practice MASTG-BEST-0068 https://github.com/OWASP/mastg/blob/master/best-practices/MASTG-BEST-0068.md

**Linux specifics**
- ArchWiki GNOME Keyring (PAM unlock): https://wiki.archlinux.org/title/GNOME/Keyring
- git-credential-manager headless Secret Service doc: https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/secretservice-headless.md
- Default-collection failure modes: https://github.com/docker/secrets-engine/issues/56
- Keyutils persistence/expiry (man pages referenced from crate docs): https://www.man7.org/linux/man-pages/man7/persistent-keyring.7.html , https://www.man7.org/linux/man-pages/man7/session-keyring.7.html

**Backend credential grounding**
- FreshRSS GReader API (ClientLogin, tokens): https://freshrss.github.io/FreshRSS/en/developers/06_GoogleReader_API.html ; API password rationale: https://freshrss.github.io/FreshRSS/en/users/06_Mobile_access.html ; token derivation in source: https://github.com/FreshRSS/FreshRSS/blob/edge/p/api/greader.php

**Explicitly unverified items:** community-plugin security claims (§3.2); Windows Hello KeyCredentialManager current API guidance (see open questions in [apps/reader/README.md](../../../../apps/reader/README.md#credential-storage-and-device-unlock-notes)); stronghold long-term maintenance trajectory beyond release evidence gathered.
