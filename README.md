# api-clean-shell

![CI](https://img.shields.io/github/actions/workflow/status/Matheus122125/api-clean-shell/ci.yml?branch=main&label=CI) ![Rust](https://img.shields.io/badge/rust-1.70+-DEA584) ![License](https://img.shields.io/github/license/Matheus122125/api-clean-shell?color=blue) ![Version](https://img.shields.io/badge/version-2.6.6-green)

api-clean-shell is a Rust command-line tool for high-throughput text transformation. It reads files, trims whitespace, adds line numbers, and writes formatted output. Powered by Clap for argument parsing, Rayon for parallelism, and Serde for structured config. Includes unit tests and assert_cmd integration tests.

## Features

- Integration tests with assert_cmd and predicates
- Serde Serialize/Deserialize for structured configuration (Config struct)
- Rayon-powered parallel line processing for large files
- Stdin support: `cat file.txt | api-clean-shell --output -`
- 100% safe Rust -- no unsafe blocks
- Verbose mode with timing (Instant::now/elapsed) and line count
- Clap derive macros for ergonomic CLI arguments (--input, --output, --verbose)

## Prerequisites

- Rust 1.70 or higher (stable toolchain)
- Cargo (included with Rust)

## Installation

```bash
cargo install api_clean_shell
# or from source
git clone https://github.com/Matheus122125/api-clean-shell.git
cd api-clean-shell && cargo build --release
```

## Usage

```bash
# Process a file with default settings
api_clean_shell --input file.txt --output result.txt

# With verbose output and line numbering
api_clean_shell -v --input file.txt
# => Processed 42 lines
# => Done in 1.23ms

# Process from stdin
cat file.txt | api_clean_shell --output -
```

## Project Structure

```
api-clean-shell/
├── src/main.rs
├── tests/integration_test.rs
├── Cargo.toml
├── README.md  LICENSE  CHANGELOG.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md
├── .github/
│   ├── workflows/ci.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.md
│   │   └── feature_request.md
│   └── PULL_REQUEST_TEMPLATE.md
└── .gitignore
```

## Running Tests

```bash
cargo test
# with output
cargo test -- --nocapture
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

Quick start:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Make your changes and run tests (see [Running Tests](#running-tests) above)
4. Commit with a clear message: `git commit -am 'Add: my feature'`
5. Push to your fork: `git push origin feature/my-feature`
6. Open a Pull Request

Please ensure all tests pass before submitting a pull request.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for a list of changes and version history.

## License

This project is licensed under the MIT -- see the [LICENSE](LICENSE) file for details.

Copyright (c) 2026 leo novak.
