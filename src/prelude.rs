//! Module for wildcard importing of commonly-used structures and traits.

pub use crate::{
    // We can omit most of these, because `ParserExt` includes the intended construction mechanism.
    combinator::{As, Direct, Indirect, Recursive, end, fail, fail_with, just, success},
    cst::{AssociatedGreenCst, AssociatedRedCst},
    failure::{self, Descriptor, FailureKind, ParseFailure, ParseHint},
    input::{self, Input, LineColumn, Pattern},
    parse::{
        ParseArtifact, ParseEnvironment, ParseOutcome, ParseOutput, ParseState, Parser, ParserExt,
        ParserIntoOwnedExt, RecursiveState, TerminalFailure, environment,
    },
};
pub use either::Either;
pub use rowan::SyntaxKind;

#[cfg(feature = "logos")]
pub use crate::input::logos::{LexerStream, WithText};
