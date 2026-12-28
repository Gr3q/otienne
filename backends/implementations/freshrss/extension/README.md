# FreshRSS extension

Optional FreshRSS plugin. Approved Post-Version 0 direction: server-side per-user preference sync and a path for FreshRSS SSO/redirect sign-in. It is never required for Version 0.

If it later exposes an Otienne HTTP backend, that backend follows the [Otienne wire contract](../../../../contracts/backend/openapi/README.md) and FreshRSS authentication stays in the FreshRSS auth provider behind the [Auth seam](../../../../docs/foundations/technical/seams/auth.md). Version 0 reader access uses API-password credentials through the standard FreshRSS API; SSO/redirect support belongs to this extension path.

Placeholder: not implemented; FreshRSS extension tooling applies when work starts.
