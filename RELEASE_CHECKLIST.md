# WhisperingToad Internal Beta Release Checklist

## Functional validation
- [ ] Create a new project from the Projects tab.
- [ ] Create and save a crawl profile with URL parameter controls.
- [ ] Start a crawl run and verify status transitions (`running` -> `finished`/`failed`).
- [ ] Confirm pages table returns crawl output with filters and pagination.
- [ ] Confirm issues table returns issue records with filters and pagination.
- [ ] Export `pages.csv` and `issues.csv` to explicit paths and verify deterministic headers.

## Quality gates
- [ ] `pnpm build` succeeds.
- [ ] `cargo test` in `/src-tauri` passes.
- [ ] CI workflow (`CI`) is green on pull request.

## Packaging
- [ ] `Tauri Build Matrix` workflow succeeds for macOS, Windows, Linux.
- [ ] Artifacts uploaded from `src-tauri/target/release/bundle/` are downloadable.
- [ ] Internal tester notes include known limitations (no JS rendering, public pages only, no auth).
