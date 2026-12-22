# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-22

### Added
- Added user-defined failure payloads via `ParseEnvironment::FailurePayload` and related traits.
- Added partial CST retention prior to termination of parsing via failure.
- Added [`stacker`](https://docs.rs/stacker/latest/stacker/) support at `Recursive` boundaries.
- Added derived combinators on `ParserExt`:
    - `delimited_by`
    - `separated_by`
    - `separated_by1`
    - `or_default`

### Changed
- **Breaking:** Changed `ParserExt::check` to construct and retain CST and diagnostic information, in full.
- **Breaking:** Renaming of items and addition of type parameter in `ParseFailure`.
- **Breaking:** Renaming of items and addition of required associated type in `ParseEnvironment`.
- **Breaking:** Changed type definition and methods of `TerminalFailure` and `input::Matches`.
- **Breaking:** Changed type bounds on `combinator::TryMap` / `ParserExt::try_map` to be based on user-defined failure payloads.
- **Breaking:** Changed type alias of derived combinator `ParserExt::optional`.

### Fixed
- **Breaking:** Improvements to CST construction, allowing for whitespace or trivia tokens to be excluded from node attachment transformations for `Node`, `Association` and `Recover` operations.
- Fixed `Display` and `Error` implementation of `failure::types::Rich` for `ExpectedFound` variant.

## [0.1.0] - 2026-11-18

Initial release.

[0.2.0]: https://github.com/lithostruct/biparse/releases/tag/v0.2.0
[0.1.0]: https://github.com/lithostruct/biparse/releases/tag/v0.1.0