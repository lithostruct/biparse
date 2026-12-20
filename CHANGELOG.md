# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

User-defined failure payloads, along with minor convenience additions and optimizations.

### Added
- User-defined failure payloads via `ParseEnvironment::FailurePayload`.
- [`stacker`](https://docs.rs/stacker/latest/stacker/) support at `Recursive` boundaries.
- `ParserExt::check` constructs and retains CST and diagnostic information, in full.
- Support for user-defined failure payloads in `ParseEnvironment` and related traits.
- Retaining of partial CST constructed prior to termination of parsing.
- Derived combinators on `ParserExt`:
    - `delimited_by`
    - `separated_by`
    - `separated_by1`
    - `or_default`

### Changed
- Opaque `input::Matches` with type invariants, allowing for `std::borrow::Borrow` instead of references.
- Renaming of items and addition of type parameter in `ParseFailure`.
- Renaming of items and addition of required associated type in `ParseEnvironment`.
- Changed type bounds on `combinator::TryMap` / `ParserExt::try_map` to be based on user-defined failure payloads.
- Improvements to CST construction, allowing for whitespace or trivia tokens to be excluded from node attachment transformations.
- Enabling CST trivia exclusion for `Node`, `Association` and `Recover` operations.
- Changed signature of derived combinator `ParserExt::optional`.

### Fixed
- `Error` implementation of `failure::types::Rich` for `ExpectedFound` variant.

## [0.1.0] - 2026-11-18

Initial release.

[0.1.0]: https://github.com/lithostruct/biparse/releases/tag/v0.1.0