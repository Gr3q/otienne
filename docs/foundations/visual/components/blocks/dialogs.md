# Dialogs

Centred overlays for confirmations and interruptions: session expired (S-02), Reset Feed controls confirmation (S-19), Sign out confirmation (S-09), and deferred dirty-form discard prompts (Add feed). Non-destructive changes do not use dialogs.

## Anatomy

Scrim (`color.scrim.dialog`), centred dialog surface (`color.background.screen`, `radius.dialog`, `shadow.dialog`), title (`typography.title.dialog`), body copy, and an action row (safe/cancel action plus explicit confirm/destructive action). Wider widths align actions to the trailing edge; narrow screens stack actions. No heavy blur and no blocking spinner.

- **Session expired** — title "Your session expired", body explains preserved context, actions "Sign in" and "Not now"; triggered mid-action copy explains saving the change.
- **Reset Feed controls** — title "Reset Feed controls?", body lists exactly what resets and what never changes (dismissed, read later, stars, reading state, progress), actions Cancel / Reset.
- **Sign out** — title "Sign out?", body explains saved sign-in/credentials and active connection are removed while local articles/settings/state stay hidden until signing in again; when pending changes exist, lists affected items grouped by type and explains they stay and sync after signing in, with "Keep me signed in" as the safe default and "Sign out anyway"; no forced block.
- **Remove account** — title "Remove account?", body explains saved sign-in/credentials, local articles/settings/state, queued changes, and connection for this account are removed while other accounts stay; destructive confirm "Remove account" is explicit, Cancel is the safe default, and pending changes are explained as discarded; no forced block.
- **Discard draft (deferred)** — title/enum prompt "Discard this feed?" with Keep editing / Discard.

## States

Open: fade/minimal lift with no heavy motion; reduced motion instant/fade; focus trapped inside; Escape/Back equals the safe close (Not now/Cancel); focus returns to opener on close. When a dialog opens from a sheet, the sheet stays mounted beneath it so closing the dialog returns to the sheet and focus to its opener. Action busy state shows inline activity and prevents double submit while preserving context; error shown inline and dialog does not silently dismiss. Destructive confirmations always require explicit confirm; safe default receives initial focus.

## Tokens

`color.scrim.dialog`, `color.background.screen`, `color.border.default` / `strong`, `color.text.primary` / `muted` / `control`, `color.accent.caution.*` (provisional, for destructive emphasis and warning text; never the only cue), `shadow.dialog`, `radius.dialog`, `typography.title.dialog` / `body.ui` / `button`, `motion.duration.standard` / `large`, reduced motion.

## Accessibility

- Dialog/alertdialog role with accessible name and description; focus trap, Escape close, return focus to opener.
- Safe default focused; destructive action clearly labelled and described; keyboard operable; targets at least 44×44px.
- Errors/status announced; 200% scaling; no counts; works with no motion; contrast AA both themes.

## Related

State designs: [M-107 — Dialogs](../mocks.html#M-107). Mocks: M-18 (session expired), M-85 (Reset Feed controls confirmation). Account/sign-out entry in M-91; sign-out dialog copy in [screen-specs](../../../../experience/screen-specs.md#s-09--account-menu--sign-out-confirmation); deferred discard prompt in S-10/S-12. Requirements: AUTH-05, AUTH-08, CUR-10, VIS-22, A11Y-03. Tokens: [tokens](../../tokens/README.md), [themes](../../themes/README.md).
