# Contributing to DiffScan

Thank you for contributing to DiffScan! As an open-source project designed for long-term production maintenance, we follow strict quality standards.

## Code of Conduct

Please read and follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Development Guidelines

### Branch Naming Conventions

Use descriptive branch prefixes followed by short summaries:
- `feature/` for new capabilities (e.g. `feature/parallel-io`)
- `bugfix/` for resolving issues (e.g. `bugfix/symlink-cycle`)
- `docs/` for writing documentation (e.g. `docs/cli-options`)
- `perf/` for speed/memory optimizations (e.g. `perf/lsh-tuning`)

### Commit Message Conventions

We follow the Conventional Commits specification:
- `feat: add blake3 hash support`
- `fix: prevent cyclic symlink panics`
- `docs: update installation instructions`
- `perf: decrease memory allocations in minhash`

### Pull Request Workflow

1. Fork the repository and create your branch from `main`.
2. Ensure your changes compile without warnings: `cargo check`.
3. Format your code with `cargo fmt`.
4. Ensure all tests pass: `cargo test`.
5. Submit your PR and request review from maintainers.

## Coding Standards

- **Rust Edition**: Rust 2024 Edition.
- **Safety**: Avoid `unsafe` unless mathematically required and vetted.
- **Modularity**: Implement clean boundaries between core logic and platform wrappers.
- **Errors**: Return `Result<T, DiffScanError>` instead of using `panic!` or `unwrap()`.
- **Formatting**: Adhere to default `rustfmt` rules.
