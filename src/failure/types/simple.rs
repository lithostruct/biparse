use std::{borrow::Cow, fmt::Debug};

use either::Either;
use thiserror::Error;

use crate::{
    failure::{FailureKind, ParseFailure, UnboundedRecursion},
    input::{Input, LineColumn},
};

/// Simplistic failure kind, discarding all payload information of [`FailureKind`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
pub enum SimpleKind {
    /// Expected a certain pattern, failed to match.
    /// This may correspond to a cursor location in which the input diverges.
    #[error("expected-found mismatch")]
    ExpectedFound,
    /// Failure caused by the [`Fail`](crate::combinator::Fail) primitive combinator.
    #[error("primitive failure{}", .message.as_ref().map_or_else(String::new, |inner| format!(": {inner}")))]
    FailPrimitive {
        /// Optional message to be transmitted.
        message: Option<Cow<'static, str>>,
    },

    /// Undefined recursive parser. This is always fatal.
    #[error("undefined parser{}", .name.as_ref().map_or_else(String::new, |inner| format!(": {inner}")))]
    UndefinedParser {
        /// Optional name of the recursive parser.
        name: Option<Cow<'static, str>>,
    },
    /// Dropped recursive parser. This is always fatal.
    #[error("dropped parser{}", .name.as_ref().map_or_else(String::new, |inner| format!(": {inner}")))]
    DroppedParser {
        /// Optional name of the recursive parser.
        name: Option<Cow<'static, str>>,
    },
    /// Non-growing repetition in [`Repetition`](crate::combinator::Repetition). This is always fatal.
    #[error("non growing repetition")]
    NonGrowingRepetition,
    /// Non-growing repetition in [`Repetition`](crate::combinator::Repetition). This is always fatal.
    #[error("insufficient repetition")]
    InsufficientRepetition,

    /// Unknown failure.
    ///
    /// This typically results from compositing of distinct failure kinds.
    #[error("unknown failure")]
    Unknown,

    /// Unbounded recursion.
    /// Note that provenance information is not retained,
    /// and is tracked independently in [`Simple`]
    #[error("unbounded recursion")]
    UnboundedRecursion,
}
impl<I: Input + ?Sized> From<FailureKind<I>> for SimpleKind {
    fn from(value: FailureKind<I>) -> Self {
        match value {
            FailureKind::ExpectedFound { .. } => SimpleKind::ExpectedFound,
            FailureKind::FailPrimitive { message } => SimpleKind::FailPrimitive { message },
            FailureKind::UndefinedParser { name } => SimpleKind::UndefinedParser { name },
            FailureKind::DroppedParser { name } => SimpleKind::DroppedParser { name },
            FailureKind::NonGrowingRepetition { .. } => SimpleKind::NonGrowingRepetition,
            FailureKind::InsufficientRepetition { .. } => SimpleKind::InsufficientRepetition,
        }
    }
}
impl From<UnboundedRecursion> for SimpleKind {
    fn from(_value: UnboundedRecursion) -> Self {
        SimpleKind::UnboundedRecursion
    }
}

/// Failure type retaining positional and simplistic kind identification.
///
/// Supplementary failure information is not retained.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
#[error("{line_col} {kind}")]
pub struct Simple<E> {
    /// The line-column position at which this failure occurred.
    pub line_col: LineColumn,
    /// The kind of failure. *Discards* payload information.
    #[source]
    pub kind: Either<SimpleKind, E>,
    recursive_info: Vec<(LineColumn, UnboundedRecursion)>,
}
impl<E: Debug + Clone> ParseFailure<E> for Simple<E> {
    fn native_at<I: Input + ?Sized>(input: &I, cursor: I::Cursor, kind: FailureKind<I>) -> Self {
        Simple {
            kind: Either::Left(kind.into()),
            line_col: input.to_line_col(cursor),
            recursive_info: Vec::new(),
        }
    }
    fn from_payload_at<I: Input + ?Sized>(input: &I, cursor: I::Cursor, error: E) -> Self {
        Simple {
            kind: Either::Right(error),
            line_col: input.to_line_col(cursor),
            recursive_info: Vec::new(),
        }
    }
    fn composite<I: Input + ?Sized>(
        input: &I,
        cursor: I::Cursor,
        branches: impl IntoIterator<Item = Self>,
    ) -> Self {
        let line_col = input.to_line_col(cursor);
        let branches = branches.into_iter().collect::<Vec<_>>();

        let kind = if !branches.is_empty()
            && branches.windows(2).all(|slice| {
                slice[0].kind.as_ref().is_left_and(|left_inner| {
                    slice[1]
                        .kind
                        .as_ref()
                        .is_left_and(|right_inner| left_inner == right_inner)
                })
            }) {
            branches[0].kind.clone()
        } else {
            Either::Left(SimpleKind::Unknown)
        };

        // We can short-circuit if the kind is not unbounded recursion.
        // This eliminates composites that don't solely consist of unbounded recursion failures.
        match kind {
            Either::Left(SimpleKind::UnboundedRecursion) => {
                let mut recursive_info: Vec<(LineColumn, UnboundedRecursion)> = Vec::new();
                for branch in branches {
                    recursive_info.extend(branch.recursive_info);
                }
                Simple {
                    kind,
                    line_col,
                    recursive_info,
                }
            }
            _ => Simple {
                kind,
                line_col,
                recursive_info: Vec::new(),
            },
        }
    }
    fn supplement(self, _: Self) -> Self {
        self
    }

    fn unbounded_recursion<I: Input + ?Sized>(
        input: &I,
        cursor: I::Cursor,
        info: UnboundedRecursion,
    ) -> Self {
        let line_col = input.to_line_col(cursor);
        Simple {
            kind: Either::Left(SimpleKind::UnboundedRecursion),
            recursive_info: vec![(line_col, info)],
            line_col,
        }
    }
    fn is_unbounded_recursion_at<I: Input + ?Sized>(
        &self,
        input: &I,
        cursor: I::Cursor,
        info: UnboundedRecursion,
    ) -> bool {
        let line_col = input.to_line_col(cursor);
        self.recursive_info.contains(&(line_col, info))
    }
}
