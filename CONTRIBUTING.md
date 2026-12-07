# Contributing to GitRutero

Thank you for your interest in contributing to GitRutero! This document outlines the process for contributing to this project.

## Code of Conduct

By participating in this project, you agree to abide by our Code of Conduct. Please be respectful and constructive in all interactions.

## Getting Started

### Prerequisites

- **Rust** (stable, `x86_64-pc-windows-gnu` toolchain on Windows)
- **MinGW-w64** (via MSYS2 on Windows) for linking
- **Git** for version control

### Development Setup

1. Fork the repository on GitHub
2. Clone your fork locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/gitrutero.git
   cd gitrutero
   ```
3. Install the Rust toolchain:
   ```bash
   rustup toolchain install stable-x86_64-pc-windows-gnu
   rustup default stable-x86_64-pc-windows-gnu
   ```
4. On Windows, install MSYS2 and MinGW:
   ```bash
   # In MSYS2 terminal:
   pacman -S --noconfirm mingw-w64-x86_64-toolchain
   ```
5. Build the project:
   ```bash
   cargo build --workspace
   ```

## Project Structure

```
gitrutero/
├── crates/
│   ├── gitrutero-core      # Domain models, persistent store, keyring vault
│   ├── gitrutero-diff      # Pure-Rust diff parser, hunk splitter
│   ├── gitrutero-git       # Local git operations, universal clone
│   ├── gitrutero-github    # Async GitHub/multi-forge REST client
│   ├── gitrutero-sync      # Background sync daemon, ETag caching
│   ├── gitrutero-ui        # iced GPU UI, charts, theme
│   └── gitrutero-app       # CLI & desktop GUI launcher
├── docs/                   # Documentation & branding assets
├── .github/workflows/      # CI/CD pipelines
└── Cargo.toml              # Workspace root
```

## Development Workflow

### Making Changes

1. Create a feature branch:
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. Make your changes following the coding standards below

3. Run the test suite:
   ```bash
   cargo check --workspace --tests
   cargo test --workspace
   ```

4. Run clippy and fmt:
   ```bash
   cargo clippy --workspace -- -D warnings
   cargo fmt --check --workspace
   ```

5. Commit your changes with a conventional commit message:
   ```bash
   git commit -m "feat: add amazing feature"
   ```

6. Push to your fork and open a Pull Request

### Coding Standards

- **Rust Edition**: 2021
- **Formatting**: `rustfmt` (run `cargo fmt`)
- **Linting**: `clippy` with `-D warnings` (no warnings allowed)
- **Commits**: [Conventional Commits](https://www.conventionalcommits.org/)
  - `feat:` - new feature
  - `fix:` - bug fix
  - `docs:` - documentation only
  - `refactor:` - code restructuring
  - `test:` - adding tests
  - `chore:` - maintenance

### Testing

- All new features must include tests
- Run `cargo test --workspace` before submitting
- Tests should be deterministic and not require network access (use `--offline` where possible)

### Documentation

- Update relevant docs in `docs/` when adding features
- Keep `README.md` and `DESIGN_AND_ARCHITECTURE.md` current
- Document public APIs with rustdoc comments

## Pull Request Process

1. Ensure your PR passes all CI checks (check, test, build, clippy, fmt)
2. Keep PRs focused - one feature/fix per PR
3. Update documentation as needed
4. Respond to review feedback promptly
5. Squash commits before merge if requested

## Architecture Guidelines

### Invariants (MUST NOT BREAK)

1. **Single-Writer Persistence**: Background tasks MUST NOT call `store.save()` directly. They return deltas; only the UI thread merges and saves.

2. **ETag 304 Cache Preservation**: On `304 Not Modified`, `run_full_sync_cycle` MUST reuse `store.data.cached_cloud_repos` so `CloudOnly` repos never vanish.

3. **Pure Rust Only**: No C-compiler dependencies. No `libgit2-sys`, `git2`, `rusqlite` (bundled), `ring`, or `tree-sitter` C builds. Use async `git` CLI subprocesses and pure-Rust crates.

### UI Philosophy

- **Apple design philosophy**: Smooth animations (60 FPS), `ease_out_cubic`/`ease_out_expo` curves
- **Three modes**: Easy (Simple), Flow, Pro - progressive disclosure
- **Idle CPU = 0%**: No animation ticks when static
- **GPU-first**: iced 0.13.1 + wgpu

## Reporting Issues

- Use GitHub Issues for bugs and feature requests
- Include steps to reproduce, expected vs actual behavior
- Specify OS, Rust version, and GitRutero version

## Security

- Report security vulnerabilities privately via GitHub Security Advisories
- Do not commit secrets, tokens, or credentials
- The `.gitignore` excludes `.env`, credentials, and local config

## License

By contributing, you agree that your contributions will be licensed under the project's license (MIT OR Apache-2.0).