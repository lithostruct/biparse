# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

### Added
- User-defined failure payloads via `ParseEnvironment::FailurePayload`.

### Changed
- `ParserExt::check` constructs and retains CST and diagnostic information, in full.
- `input::Matches` with type invariants, allowing for `std::borrow::Borrow` instead of references.
- `parse::TerminalFailure` retains the partial CST constructed prior to termination of parsing.
- Renaming of items and addition of type parameter in `ParseFailure`.
- Renaming of items and addition of required associated type in `ParseEnvironment`.
- Changing of type bounds on `combinator::TryMap` / `ParserExt::try_map` to be based on user-defined failure payloads.

### Fixed
- `Error` implementation of `failure::types::Rich` for `ExpectedFound` variant.

## [0.1.0] - 2026-11-18

Initial release.

[0.1.0]: https://github.com/lithostruct/biparse/releases/tag/v0.1.0