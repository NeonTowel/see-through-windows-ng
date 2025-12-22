# Automatic Semantic Versioning

This document describes the automatic semantic versioning system for See-Through Windows NG, which manages version numbers across debug builds, development builds, and official releases.

## Overview

The versioning system implements three-tier semantic versioning with automatic bumping:

- **Release versions**: Semantic versioning (MAJOR.MINOR.PATCH) for official releases
- **Development builds**: Semantic version + dev build number (MAJOR.MINOR.PATCH-dev.BUILD) for debug/dev builds
- **Version rollover**: Each version component (major, minor, patch) increments from 0–9, then resets and bumps the next component

## Versioning Scheme

### Release Version Format

```
MAJOR.MINOR.PATCH
```

Examples: `0.1.0`, `0.2.0`, `1.0.0`, `1.2.3`

### Development Build Format

```
MAJOR.MINOR.PATCH-dev.BUILD
```

Examples: `0.1.0-dev.1`, `0.1.0-dev.2`, `0.1.0-dev.15`

The development build number increments with each `task build` command until a release is created, at which point it resets to 0.

## Version Rollover Rules

Each semantic version component operates on a 0–9 cycle:

### Patch Version Rollover
```
0.1.0 → 0.1.1 → 0.1.2 → ... → 0.1.9 → 0.2.0
```
After patch reaches 9, reset to 0 and increment minor.

### Minor Version Rollover
```
0.9.0 → 0.9.1 → ... → 0.9.9 → 1.0.0
```
After minor reaches 9, reset to 0 and increment major.

### Major Version Rollover
```
9.0.0 → 9.0.1 → ... → 9.9.9 → 0.0.0
```
After major reaches 9, reset entire version to 0.0.0 (for projects with extended lifespan).

### Example Sequence

A typical release cycle demonstrates the versioning flow:

```
0.1.0-dev.0   (initial release, Cargo.toml)
0.1.0-dev.1   (task build)
0.1.0-dev.2   (task build)
0.1.0-dev.3   (task build)
0.1.0         (task release) → patch bumps, Cargo.toml = 0.1.0, buildnumber reset
0.1.1-dev.1   (task build) → new dev cycle begins
0.1.1-dev.2   (task build)
0.1.1         (task release) → Cargo.toml = 0.1.1, buildnumber reset
...
0.1.9-dev.N   (dev builds)
0.2.0         (task release) → patch reached 9, bump minor, reset patch
0.2.0-dev.1   (task build)
```

## File Structure

The versioning system uses the following files:

### `.buildnumber`
Persistent file tracking the current development build number.

**Format:**
```
1
```

**Location:** Repository root

**Purpose:** Incremented by `task build` on each debug build; reset to 0 on release.

**Git handling:** Committed to repository for consistency across team/CI.

### `Cargo.toml`
Stores the semantic release version.

**Example:**
```toml
[package]
name = "see-through-windows-ng"
version = "0.1.0"
edition = "2024"
```

**Update rule:**
- `task release` bumps patch (or rolls over per rules above)
- `task build` does NOT modify Cargo.toml (dev version only in code)

## Build Workflow

### Development Build (`task build`)

**Command:**
```bash
task build
```

**Behavior:**
1. Read base version from `Cargo.toml` → `BASE_VERSION`
2. Read or initialize `.buildnumber` → `BUILD_NUM`
3. Increment `.buildnumber` → `BUILD_NUM + 1`
4. Write updated `.buildnumber`
5. Execute: `cargo build`
6. Embed version string in binary: `BASE_VERSION-dev.BUILD_NUM`

**Result:** Debug binary with embedded dev version: `0.1.0-dev.4`

### Release Build (`task release`)

**Command:**
```bash
task release
```

**Behavior:**
1. Read version from `Cargo.toml` → `CURRENT_VERSION` (e.g., `0.1.0`)
2. Parse MAJOR.MINOR.PATCH components
3. Apply rollover rules:
   - If PATCH < 9: increment PATCH
   - Else if MINOR < 9: reset PATCH to 0, increment MINOR
   - Else if MAJOR < 9: reset MINOR and PATCH to 0, increment MAJOR
   - Else: reset all to 0.0.0
4. Compute `NEXT_VERSION`
5. Update `Cargo.toml` with `NEXT_VERSION`
6. Reset `.buildnumber` to 0
7. Execute: `cargo build --release`
8. Create git tag: `v{NEXT_VERSION}` (optional, requires git integration)
9. Commit changes (optional, requires git integration)

**Result:** Release binary `see-through-windows-ng.exe` with version string: `0.1.1`

**Example:**
```
Current: version = "0.1.0" in Cargo.toml
After: version = "0.1.1" in Cargo.toml
Git tag: v0.1.1 (optional)
```

### Debug Run (`task run`)

**Command:**
```bash
task run
```

**Behavior:**
Same as `task build`, followed by execution of debug binary.

## Implementation Details

### Cargo.toml Integration

The version string in `Cargo.toml` is the canonical source for release versions. Dev builds compute their version dynamically at compile time.

**Option A: Environment Variable Injection**
At build time, the build script reads `.buildnumber` and injects version via `CARGO_CFG_VERSION` or similar, allowing `env!()` macros to embed the version.

**Option B: Build Script (build.rs)**
A `build.rs` file reads `.buildnumber` and generates a Rust constant used throughout the application.

**Option C: Taskfile Preprocessing**
The Taskfile directly invokes a script that updates a temporary version file before calling `cargo build`.

**Helper CLI (`src/bin/versioning.rs`)**
`task build` now runs `cargo run --bin versioning -- build`, which increments `.buildnumber` before the debug build, while `task release` runs `cargo run --bin versioning -- release` to apply the rollover rules, update `Cargo.toml`, and reset the build counter.

### Version Persistence in Binary

The version string should be accessible at runtime:
- Embedded in binary as a constant string
- Reported in: Help output, tray icon tooltip, window title, or debug logs
- Used for update/upgrade checks (future feature)

### Git Integration (Optional)

For teams using git flow:
- `task release` can optionally create git commits and tags
- Enables changelog generation: `git log v0.1.0..v0.1.1`
- Should not force-push; requires manual verification before tagging

## Edge Cases

### Case 1: Rollover at Patch Boundary
```
Cargo.toml: version = "0.1.9"
After task release:
Cargo.toml: version = "0.2.0"
.buildnumber: 0
```

### Case 2: Rollover at Minor Boundary
```
Cargo.toml: version = "0.9.9"
After task release:
Cargo.toml: version = "1.0.0"
.buildnumber: 0
```

### Case 3: Multiple Dev Builds Before Release
```
0.1.0-dev.0   (initial)
0.1.0-dev.1   (task build)
0.1.0-dev.2   (task build)
0.1.0-dev.3   (task build)
0.1.0-dev.4   (task build)
```

### Case 4: Release Without Prior Build
```
task release from fresh repo
→ Reads Cargo.toml: 0.1.0
→ Bumps to 0.1.1
→ Resets .buildnumber to 0
→ Builds release binary
```

### Case 5: Build After Release
```
After task release (Cargo.toml now 0.1.1, .buildnumber = 0)
task build:
→ Reads Cargo.toml: 0.1.1
→ Increments .buildnumber to 1
→ Builds binary: 0.1.1-dev.1
```

## Task Commands Reference

### Existing Tasks (Cargo-based)

```bash
task check        # Type-check without building
task fmt          # Format Rust code
task clippy       # Lint with warnings-as-errors
task build        # Development build with auto version
task release      # Release build with version bump
task run          # Run debug binary
task clean        # Clean build artifacts
```

### New/Modified Tasks for Versioning

The `build` and `release` tasks must be enhanced to support automatic versioning:

**`task build`** should:
- Increment `.buildnumber`
- Inject dev version into binary
- Run `cargo build`

**`task release`** should:
- Read and bump version in `Cargo.toml`
- Reset `.buildnumber`
- Run `cargo build --release`
- Optionally create git tag and commit

## Implementation Checklist

- [ ] Add `.buildnumber` file to repository root (initialize to 0)
- [ ] Create or modify `build.rs` to read `.buildnumber` and generate version constant
- [ ] Update `Taskfile.yaml`:
  - Modify `build` task to increment `.buildnumber` before cargo build
  - Modify `release` task to bump version and reset `.buildnumber`
  - Optionally add git integration (tagging, committing)
- [ ] Update `src/main.rs` to embed and display version string
- [ ] Document version string in:
  - Binary help output or about dialog
  - System tray tooltip or menu
  - Build artifacts (release notes, assets)
- [ ] Test version rollover edge cases
- [ ] Update project README with versioning explanation

## Migration Notes

**Current State:**
- `Cargo.toml` hardcodes `version = "0.1.0"`
- No `.buildnumber` file exists
- No automated version bumping

**Migration Steps:**
1. Create `.buildnumber` file with content `0`
2. Commit `.buildnumber` to repository
3. Modify `Taskfile.yaml` with version bumping logic
4. Create or update `build.rs` for version injection
5. Update `main.rs` to use the injected version constant
6. Test all build and release workflows
7. Document in team wiki or onboarding guide

## Future Enhancements

- **Pre-release versions**: Support `-alpha`, `-beta`, `-rc` suffixes (e.g., `0.2.0-rc.1`)
- **Build metadata**: Add git hash or build timestamp (e.g., `0.1.0+2024.12.22.abcd1234`)
- **Version files**: Generate VERSION or version.txt in release artifacts
- **Changelog automation**: Generate CHANGELOG.md from git commits between releases
- **Update checking**: Embedded version used for auto-update mechanisms
- **Version display**: Show version in app UI, tray tooltip, or window title
