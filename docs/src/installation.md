# Installation

DiffScan can be used either as a command-line tool or as a dependency in a Rust workspace.

## Install the CLI Tool

Ensure you have Rust and Cargo installed (v1.85.0+ for Rust 2024 Edition support). You can install the executable directly from the GitHub repository:

```bash
cargo install --git https://github.com/muhammad-fiaz/diffscan
```

This compiles the release binary and adds it to your Cargo bin path. You can verify it works by running:

```bash
diffscan --version
```

## Build from Source

To compile the binary locally:

```bash
git clone https://github.com/muhammad-fiaz/diffscan.git
cd diffscan
cargo build --release
```

The generated binary is located at `target/release/diffscan`.

## Adding as a Library Dependency

To use the library in a Rust project, reference it in your workspace/project `Cargo.toml`:

```toml
[dependencies]
diffscan = { git = "https://github.com/muhammad-fiaz/diffscan" }
```
