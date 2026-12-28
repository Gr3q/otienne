# Conventional Commits for PRs

PR titles use [Conventional Commits](https://www.conventionalcommits.org/) format (e.g. `docs(mocks): …`, `fix(reader): …`). PRs are squash-merged, so the PR title becomes the commit message; individual commits within a branch need not follow the format.

- **`feat` and `fix` are reserved for user-facing changes.** Use them only when the change is observable by end users (UI or behaviour). For non-user-facing work use another allowed type such as `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `style`, or `revert`.
- **For `feat`,** use a short description that would make sense to a user.
- **For `fix`,** use the high-level problem as the description, not the implementation mechanism.
- **If none of the allowed types fit,** stop and ask rather than forcing `feat`/`fix`.
- **Keep the title high-level and non-technical** where the change is user-visible; the description and diff cover implementation details.
