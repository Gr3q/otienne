# Mocks — Connect to a reader and sign in

Frames owned by this use case: [open mock page](mocks.html).
- **[M-01](mocks.html#M-01)** — S-01 redirect sign-in · SSO/OIDC/reverse-proxy handoff; waiting shows Open browser / Cancel; no fields; external failure returns to error variant (in-app Cancel stays quiet).
- **[M-92](mocks.html#M-92)** — S-01 connect · fresh unselected Service placeholder "Select a service", Continue disabled; selecting a service reveals its data-location help and server address when required.
- **[M-93](mocks.html#M-93)** — S-01 credentials · representation-directed username + API password form.
- **[M-164](mocks.html#M-164)** — S-01 connect · On this device (local backend) selected, all-local help, no server address.
- **[M-165](mocks.html#M-165)** — S-01 credentials · local username-only sign-in (provisional, no password).
- **[M-166](mocks.html#M-166)** — S-01 connect · FreshRSS (extension) service selected, all-server target help, server address; Version 0 preferences stay local per user (Account device note).
- **[M-167](mocks.html#M-167)** — S-01 unreachable with local network access missing (Android 17+) · Allow local network, Try again, Change server.
- **[M-168](mocks.html#M-168)** — S-01 unreachable with local network access blocked (Android 17+) · Open settings, Try again, Change server.
- **[M-94](mocks.html#M-94)** — S-01 credential error · plain error, entered values kept (password masked).
- **[M-109](mocks.html#M-109)** — S-01 saved accounts · switch between saved accounts (stored access restores/activates locally, including offline with cached content + offline indicator), `FreshRSS (GReader) · server`, `FreshRSS (extension) · server`, or `On this device`, Sign in needed when saved access is missing, Add another account, per-account Remove.
