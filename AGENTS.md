## Agent skills

### Issue tracker

Issues are tracked as local Markdown under `.scratch/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Use the default five-role vocabulary. See `docs/agents/triage-labels.md`.

### Domain docs

This is a single-context repository. See `docs/agents/domain.md`.

## Commit convention

Use [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): description`. Scope is optional.

Release notes are generated from these types:

- `feat` — Added
- `fix` — Fixed
- `perf`, `refactor` — Changed
- `chore` — Internal
- `test`, `build`, `ci`, `docs` — not listed

## Releases

Releases are managed by release-please (`.github/workflows/release-please.yml`). Every push to `main` updates the `chore: release x.y.z` pull request. Merging it tags `vX.Y.Z`, creates the GitHub Release, and attaches `window-warden.exe` with its `.sha256`.

Do not edit the version in `Cargo.toml`/`Cargo.lock` or `CHANGELOG.md` by hand.

## 作品集（apex-code-integration: v1）

本專案列在 zoosewu 的作品集：https://zoosewu.github.io/apex-code/
- 截圖：依 https://github.com/zoosewu/apex-code/blob/main/docs/SCREENSHOTS.md 放在 `docs/screenshots/`；
  介面有明顯改變時一併更新截圖與 captions.json
- 要顯示「作者的其他專案」時：依 https://github.com/zoosewu/apex-code/blob/main/docs/API.md 讀取 API，不要把清單寫死在本專案
- 使用者說「更新 apex-code 指引」時：讀 https://github.com/zoosewu/apex-code/blob/main/docs/INTEGRATION.md 的「變更紀錄」，
  只做從目前版本到最新版本列出的「專案要做的事」，最後把上面標題的版本號改成最新版
