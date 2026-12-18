# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3](https://github.com/airvzxf/multiplication-product-validator/compare/v0.1.2...v0.1.3) - 2026-12-18

### Dependencies

- Bump clap from 4.6.9 to 4.6.10 ([#17](https://github.com/airvzxf/multiplication-product-validator/pull/17))

### Fixed

- *(cli)* take the trial method's factorization from its own pairs ([#25](https://github.com/airvzxf/multiplication-product-validator/pull/25))
- *(factor)* try the next rho constant when both factors cycle at once ([#23](https://github.com/airvzxf/multiplication-product-validator/pull/23))

## [0.1.2](https://github.com/airvzxf/multiplication-product-validator/compare/v0.1.1...v0.1.2) - 2026-12-15

### Fixed

- *(cli)* cap --threads at 1024 and write the CSV when stdout is closed ([#20](https://github.com/airvzxf/multiplication-product-validator/pull/20))

## [0.1.1](https://github.com/airvzxf/multiplication-product-validator/compare/v0.1.0...v0.1.1) - 2026-11-21

### Performance

- split large factors with the elliptic-curve method ([#7](https://github.com/airvzxf/multiplication-product-validator/pull/7))

## [0.1.0](https://github.com/airvzxf/multiplication-product-validator/releases/tag/v0.1.0) - 2026-11-17

First release.

### Added

- Find every pair of two factors whose product is a given positive integer
  up to 2^128 − 1, printed in ascending order and written to a CSV file
  (`--name` sets its name, `--no-csv` skips it).
- Prime factorization (trial division, Miller–Rabin, Pollard's rho) to find
  the factor pairs; the CLI prints the factorization.
- `--method trial` to run the square-root search for comparison.
- `-j/--threads`, defaulting to the logical cores minus one.
- Prebuilt binaries for Linux (x86_64, aarch64), macOS (aarch64) and
  Windows (x86_64), with `SHA256SUMS` and build-provenance attestations.
  ([#2](https://github.com/airvzxf/multiplication-product-validator/pull/2))

### Fixed

- The square-root bound used an `f64` approximation that overshoots for
  large perfect squares; it now uses the exact integer square root.
- `0` is rejected with a non-zero exit code, and a CSV write failure
  exits with an error.

### Other

- Relicensed under AGPL-3.0-only.
- The crate lives at the repository root; `Cargo.lock` is tracked.
