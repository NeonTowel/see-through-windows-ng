# See-Through Windows NG

See-Through Windows NG is a Rust rewrite of the original transparency utility. It exposes the same tray-based workflow as the .NET version, keeps window visibility state in a single-thread-safe controller, and uses Slint plus winit to handle every setting window and hotkey interaction on Windows.

## Building & formatting

The repository relies on Task (go-task) as the canonical CLI interface. Every helper task lives in `Taskfile.yaml`, and the GitHub Actions workflows reuse the same commands. From the project root you can run:

- `task fmt` to format the sources,
- `task check` and `task clippy` for validation,
- `task build` for a development build (which also increments `.buildnumber`),
- `task release` to bump the Cargo version, reset `.buildnumber`, and produce an optimized release binary.

## Continuous integration

- **Pull request validation** (`.github/workflows/ci.yml`) runs on every PR targeting `devel` or `main` and enforces formatting, type checking, and linting with the same Task commands developers use locally.
- **Dev builds** are created on pushes to `devel` (`.github/workflows/dev-build.yml`). They package the `target/release/see-through-windows-ng.exe` binary plus `README-DEV.md`, attach the ZIP to a draft prerelease named `dev-{version}`, and expose generated release notes for testers.
- **Official releases** are triggered by push of a `vMAJOR.MINOR.PATCH` tag (`.github/workflows/release.yml`). The workflow ensures the tag matches `Cargo.toml`, builds the optimized binary, includes `CHANGELOG.md` in the artifact, and publishes a GitHub release marked as “Latest Release.”

## Release strategy

- Dev builds: push to `devel`. Artifacts live in draft releases tagged `dev-{version}` and include a `-dev.N` suffix derived from `.buildnumber`.
- Release builds: push a tag like `v0.1.1` after running `task release` locally so the repository version matches the tag. GitHub creates an official release with the tagged version and bundled ZIP.

## Windows compatibility

The application targets Windows 10 and later and depends on Win32 APIs through the `windows` crate plus Slint’s winit integration. All CI jobs currently run on `windows-latest` to produce native `.exe` artifacts.
