# FreshRSS CalmColumn extension

MIT-licensed; see [LICENSE](LICENSE).

Installable placeholder for the CalmColumn FreshRSS extension implementing the full CalmColumn HTTP backend contract for FreshRSS: feeds and articles, reader data/state, server-side preferences, and sync. It relies on the [ClientAuth extension](../xExtension-ClientAuth/README.md) for authentication and FreshRSS access rules.

The reader API is not implemented yet. This stub exposes `GET /api/misc.php?ext=CalmColumn&action=metadata` (`{"protocol":1,"extension_version":"0.1.0","implemented":false,"capabilities":[]}`) so the app can verify that the required FreshRSS service extension is installed and enabled and return an early error when it is missing. `FreshRSS (extension)` requires both `xExtension-ClientAuth` and `xExtension-CalmColumn`.
