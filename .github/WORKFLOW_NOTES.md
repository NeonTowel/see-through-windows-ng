# Workflow Notes

## ci.yml
- Trigger: pull requests targeting `devel` or `main`.
- Runs `task fmt -- --check`, `task check`, and `task clippy` on Windows to ensure formatting, type checking, and linting match what local Taskfile users execute.
- `fetch-depth: 0` is used so the check suite has full history if more actions are added later.

## dev-build.yml
- Trigger: every push to `devel`.
- Caches the Cargo registry and `target` directory for faster rebuilds, installs `go-task` so the existing Taskfile commands stay central, and then runs the same validation tasks before executing `task build` and a `cargo build --release` to produce an optimized binary.
- Packages `target/release/see-through-windows-ng.exe` and `README-DEV.md` into `see-through-windows-ng-{version}.zip`, where `{version}` matches the Cargo version plus the `.buildnumber` suffix used for dev builds (e.g., `0.1.1-dev.5`).
- Publishes the ZIP as a draft prerelease named `dev-{version}` with auto-generated notes and uploads the artifact for manual download.

## release.yml
- Trigger: push of tags matching `v*.*.*`.
- Validates that the tag strips its `v` prefix and matches the `version` field inside `Cargo.toml` before the build runs.
- Runs the same tasks that guard pull requests, builds a release binary, packages the binary plus `CHANGELOG.md` into a single ZIP, and creates a GitHub release that is marked as the latest release with generated release notes and the artifact attached.
