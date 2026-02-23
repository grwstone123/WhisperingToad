# WhisperingToad (MVP)

Desktop crawler and issue scanner for public websites, built with Tauri + Rust + SQLite + Vanilla TypeScript.

## Implemented MVP capabilities
- Project/profile persistence (SQLite)
- URL normalization with include/exclude parameter controls
- Async crawl runner with bounded limits (depth/URL count)
- HTML extraction: title/meta/H1/canonical/word-count/outlinks
- Issue detection: HTTP errors, missing metadata/content signals, low word count
- Tabbed desktop UI for projects, crawl config, pages, issues, and CSV export
- Deterministic UTF-8 CSV export for pages/issues
- CI + cross-platform build workflow scaffolding

## Quick start
1. Install prerequisites described in `WhisperingToad_SETUP.md`.
2. Install frontend dependencies:
   - `pnpm install`
3. Run desktop app:
   - `pnpm tauri dev`

## Useful commands
- Frontend typecheck/build: `pnpm build`
- Run Rust tests: `cd src-tauri && cargo test`
- Build release app bundle: `pnpm tauri build`

## GitHub release installers
- The build matrix workflow at `.github/workflows/tauri-build.yml` runs on version tags (`v*`).
- It builds installer-friendly bundles without DMG:
  - macOS: `.app`
  - Windows: `.msi`
  - Linux: `.AppImage` and `.deb`
- Create a release tag to trigger builds, for example:
  - `git tag v0.1.0 && git push origin v0.1.0`

## Notes
- MVP is intentionally limited to non-authenticated, non-JS-rendered HTML crawling.
- Artifacts are intended for internal beta testing and are not signed/notarized by default.
