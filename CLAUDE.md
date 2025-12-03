# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

See-Through Windows NG is a Rust rewrite of the Windows transparency utility. It allows users to make windows transparent via hotkeys and manage them from the system tray. The original .NET version is preserved in `dotnet-src/` for reference.

## Build Commands

Use Task (go-task) for all operations to ensure proper environment loading:

```bash
task check     # Type-check without full build
task fmt       # Format Rust sources
task clippy    # Run Clippy with warnings as errors
task build     # Build optimized release binary
task run       # Run debug binary
task clean     # Clean build artifacts
```

Only fall back to direct `cargo` commands if the Taskfile lacks the required operation.

## Architecture

**Single-file Rust application** (`src/main.rs`) using:
- **Slint**: UI framework with inline `.slint` markup for the settings window
- **tray-icon**: System tray integration (Windows-only)
- **winit**: Window management via Slint's unstable winit 0.30 integration

**Core pattern**: `VisibilityController` manages window show/hide state with atomic flags, handling tray icon clicks and close-to-tray behavior via `on_close_requested` and `on_winit_window_event` callbacks.

The app compiles only on Windows (`#[cfg(target_os = "windows")]`).

## Rust Standards

- All code must pass `cargo clippy -- -D warnings` with zero warnings
- Use `Result<T, E>` for fallible operations, `Option<T>` for absent values
- Prefer immutability; use interior mutability (`AtomicBool`, `Arc`) sparingly
- No comments in code; write self-documenting code with descriptive naming
- Follow DRY/KISS principles; minimize line count while maintaining readability

## Dependencies

- `slint = "1.14.1"` with `unstable-winit-030` feature
- `tray-icon = "0.21.2"` (Windows only)

Uses Rust 2024 edition.
