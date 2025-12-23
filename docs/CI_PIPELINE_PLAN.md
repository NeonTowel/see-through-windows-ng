# CI Pipeline Implementation Plan

## Overview
Add GitHub Actions workflows for automated dev and release builds with separate artifact publishing strategies.

## Artifacts Scope
- **Dev builds** (devel branch): Published to GitHub Releases as draft releases with `-dev.N` versioning
- **Release builds** (main branch via git tags): Published to GitHub Releases as stable releases
- **Package format**: Single `.zip` file containing the executable and optional README

## Implementation Steps

### Phase 1: Create GitHub Actions Workflows

#### 1.1 Dev Build Workflow (`.github/workflows/dev-build.yml`)
**Trigger**: Every push to `devel` branch

**Workflow Steps**:
1. Checkout code
2. Set up Rust toolchain (latest stable)
3. Run `task check` and `task clippy` for validation
4. Run `task build` (increments build number, creates debug binary)
5. Extract version from binary metadata or Cargo.toml (including -dev.N suffix)
6. Create artifact zip: `see-through-windows-ng-{version}.zip`
   - Include: release binary from `target/release/` (not debug, for better user experience)
   - Include: Optional `README-DEV.md` with dev build info
7. Publish as draft GitHub Release with:
   - Version tag: `dev-{version}` (e.g., `dev-0.1.1-dev.5`)
   - Auto-generated release notes from commits since last release
   - Zip file attached

**Caching**: Cache `.cargo` and `target/` directories for faster rebuilds

#### 1.2 Release Build Workflow (`.github/workflows/release.yml`)
**Trigger**: Push of git tags matching `v*.*.*` pattern (e.g., `v0.1.1`)

**Workflow Steps**:
1. Checkout code
2. Set up Rust toolchain
3. Run `task check` and `task clippy` for validation
4. Verify git tag matches version in Cargo.toml
5. Run `task release` (bumps version, resets build number, creates release binary)
6. Create artifact zip: `see-through-windows-ng-{version}.zip`
   - Include: release binary from `target/release/`
   - Include: `CHANGELOG.md` or release notes extract
7. Publish as GitHub Release (not draft) with:
   - Release name: Version from tag
   - Auto-generated release notes from commits since previous tag
   - Zip file attached
   - Mark as "Latest Release"

**Validation**: Ensure tag version matches Cargo.toml version to prevent mismatches

#### 1.3 Development Integration Workflow (`.github/workflows/ci.yml`)
**Trigger**: Pull requests against `devel` or `main` branches

**Workflow Steps**:
1. Checkout code
2. Run `task fmt --check` (verify formatting)
3. Run `task check` (type-check)
4. Run `task clippy` (lint)
5. Report results as check status

### Phase 2: Build System Integration

#### 2.1 Version Detection
Create helper script or use existing `versioning` binary to extract current version:
- Dev builds: Read from `.buildnumber` and Cargo.toml
- Release builds: Extract version from git tag

#### 2.2 Zip Packaging
Use GitHub Actions' built-in zip action or simple shell command:
```
zip -j see-through-windows-ng-{version}.zip target/release/see-through-windows-ng.exe
```

### Phase 3: Release Notes Automation

#### 3.1 Commit History Parsing
Use GitHub's `generate-changelog` action or manual commit log parsing:
- Parse commits between current tag and previous tag
- Format as markdown with proper sections (Features, Bugfixes, etc.)
- Or use `commitlint` compatible messages for structured parsing

#### 3.2 Release Notes Template
Create standard template that includes:
- Version number
- Release date
- Summary of changes (auto-generated)
- Download instructions
- Known issues (if any)

### Phase 4: Documentation

#### 4.1 Create `.github/workflows/README.md`
Document:
- How to trigger dev builds (push to devel)
- How to trigger release builds (create and push git tag)
- Release artifact naming convention
- Where artifacts are stored (GitHub Releases)

#### 4.2 Update main README.md
Add section on releases:
- Link to GitHub Releases
- How to download latest version
- Windows compatibility requirements

## Critical Files to Create/Modify

**Create**:
- `.github/workflows/dev-build.yml` - Dev build workflow
- `.github/workflows/release.yml` - Release build workflow
- `.github/workflows/ci.yml` - PR validation workflow

**Modify** (if needed):
- `Cargo.toml` - Verify version format
- `.github/WORKFLOW_NOTES.md` - Document release process for team

## Key Decisions & Trade-offs

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Dev release location | GitHub Releases (draft) | Centralized, accessible, allows easy cleanup |
| Release build trigger | Git tags | Explicit, version-controlled, prevents accidental releases |
| Release artifacts | .zip files | Standard, platform-neutral, easily downloadable |
| Artifact minimalism | Release binary only | Reduces download size, easier distribution |
| Auto-gen release notes | From commit history | Reduces manual work, consistent documentation |

## Execution Order

1. Create `.github/workflows/` directory
2. Implement and test CI workflow (pull request validation)
3. Implement and test dev-build workflow
4. Implement and test release workflow
5. Document workflows in `.github/WORKFLOW_NOTES.md`
6. Update main README.md with release links/instructions
7. Test end-to-end: dev push → release → tag push

## Notes

- The existing `versioning` binary perfectly supports this workflow (dev build incrementing, version bumping)
- Current `.buildnumber` system aligns well with dev build versioning strategy
- No external versioning tools needed - leverage existing infrastructure
- Build artifacts (~8.6 MB for release binary) are reasonable size for GitHub Releases
