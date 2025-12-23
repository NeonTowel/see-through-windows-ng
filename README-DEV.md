# See-Through Windows NG Dev Builds

Dev builds run automatically for every push to the `devel` branch. Each artifact follows the `see-through-windows-ng-{version}.zip` pattern where `{version}` mirrors the Cargo package version plus a `-dev.N` build number that is stored in `.buildnumber`.

The ZIP file contains:

- The latest `target/release/see-through-windows-ng.exe` binary.
- This `README-DEV.md`, which explains where the build came from and how to unpack it.

Every dev artifact is attached to a draft GitHub release whose tag is `dev-{version}` and whose release notes are generated from the commit history since the previous draft.
