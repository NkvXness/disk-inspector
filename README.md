# Disk Inspector

Disk Inspector is a cross-platform desktop application for analyzing disk usage.
It is built with Rust, Tauri, React, TypeScript, and Vite.

The first version focuses on read-only inspection: scanning directories,
calculating file and folder sizes, showing the largest entries, and exporting
reports. It must not delete, move, rename, or modify user files.

## Development

Install frontend dependencies:

```bash
npm install
```

Run the desktop app in development mode:

```bash
npm run tauri dev
```

Build the frontend:

```bash
npm run build
```

Lint and typecheck the frontend:

```bash
npm run lint
npm run typecheck
```

Check the Rust side:

```bash
cd src-tauri
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
```

## Project Structure

```text
src/                  React application
src/components/       Reusable UI components
src/data/             Static bootstrap data
src-tauri/            Tauri and Rust application shell
```

## Status

Day 2 development tooling is in place once frontend linting, TypeScript checks,
Rust formatting, Clippy, Rust tests, and GitHub Actions validation all run.
Scanner models and recursive disk traversal are planned for later development
days.
