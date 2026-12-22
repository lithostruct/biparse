//! Module for [`ParseEnvironment`] implementors.
//!
//! Users are encouraged to define their own zero-sized structs implementing [`ParseEnvironment`]
//! for different associated types.

use std::{
    error::Error,
    fmt::{Debug, Display},
    marker::PhantomData,
};

use crate::{
    cst::IdSupply,
    failure::{self, ParseFailure},
};

/// The trait describing additional type information required by certain parsing constructs.
///
/// This trait should be implemented by zero-sized types;
/// A value of [`ParseEnvironment`] is never constructed or used within [`Parser`](crate::parse::Parser).
pub trait ParseEnvironment: 'static {
    /// The primary supply type.
    ///
    /// Conventionally used for AST-CST associations formed by [`Associate`](crate::combinator::Associate) combinators.
    type PrimarySupply: IdSupply;
    /// The secondary supply type.
    ///
    /// Conventionally used for failure diagnostics produced by [`Recover`](crate::combinator::Recover) combinators,
    /// which correspond to specific CST regions.
    type SecondarySupply: IdSupply;

    /// The type of the failure value produced by combinators.
    ///
    /// This is typically one of the [`ParseFailure`] implementors contained in [`failure::types`].
    type Failure: ParseFailure<Self::FailurePayload>;
    /// The type of failure payloads accepted by [`Self::Failure`] for construction.
    type FailurePayload: Clone + Debug;
}

/// The minimal implementation of [`ParseEnvironment`], corresponding to [`failure::types::Minimal`].
///
/// Lowest overhead, but with the least meaningful failure messages.
#[derive(Debug, Clone, Copy)]
pub struct Minimal<E: Debug + Clone = Unit>(PhantomData<fn(E)>);
impl<E: Debug + Clone + 'static> ParseEnvironment for Minimal<E> {
    type PrimarySupply = usize;
    type SecondarySupply = usize;
    type Failure = failure::types::Minimal;
    type FailurePayload = E;
}

/// The simple implementation of [`ParseEnvironment`], corresponding to [`failure::types::Simple`].
///
/// Moderate overhead, with meaningful positional and simplistic kind information.
#[derive(Debug, Clone, Copy)]
pub struct Simple<E: Debug + Clone = Unit>(PhantomData<fn(E)>);
impl<E: Debug + Clone + 'static> ParseEnvironment for Simple<E> {
    type PrimarySupply = usize;
    type SecondarySupply = usize;
    type Failure = failure::types::Simple<E>;
    type FailurePayload = E;
}

/// The rich implementation of [`ParseEnvironment`], corresponding to [`failure::types::Rich`].
///
/// High overhead, with most information retained from the site of failure.
#[derive(Debug, Clone, Copy)]
pub struct Rich<E: Debug + Clone = Unit>(PhantomData<fn(E)>);
impl<E: Debug + Clone + 'static> ParseEnvironment for Rich<E> {
    type PrimarySupply = usize;
    type SecondarySupply = usize;
    type Failure = failure::types::Rich<E>;
    type FailurePayload = E;
}

/// A zero-sized type that is equivalent and isomorphic to unit [`()`](primitive@unit),
/// but implements [`Display`] and [`Error`], printing `"()"`.
///
/// This may be more convenient to use as the [`ParseEnvironment::FailurePayload`],
/// where the corresponding [`ParseEnvironment::Failure`] type may be able to implement
/// [`Display`] and [`Error`] when this does too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Unit;
impl Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "()")
    }
}
impl Error for Unit {}
impl From<()> for Unit {
    fn from(_: ()) -> Self {
        Unit
    }
}
impl From<Unit> for () {
    fn from(_: Unit) -> Self {
        // returns ()
    }
}
