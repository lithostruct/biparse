use std::{borrow::Borrow, marker::PhantomData};

use derive_more::{AsMut, AsRef};
use rowan::SyntaxKind;

use crate::{
    input::{Input, Pattern, PatternMatchResult},
    parse::ParseHint,
};

/// Token matching for any [`Input`] type.
///
/// While it is preferred to use `Input`-specific [`Pattern`] implementors,
/// this provides a way to work with any `Input` implementor.
/// This may be helpful for downstream implementations.
///
/// `P` should be a closure or function implementing `Fn(&REF) -> bool`
/// for some [`Input`] implementor `I` over some lifetime `'src`.
/// In other words, the closure should [`Borrow<Borrowed = REF>`] the token produced by the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, AsRef, AsMut)]
pub struct Matches<P, REF: ?Sized> {
    /// The syntax kind corresponding to a successful match. Fixed.
    pub kind: SyntaxKind,
    /// A token predicate. Meaningful for `P : Fn(&I::Token<'src>) -> bool` for some `I : Input` only.
    #[as_ref]
    #[as_mut]
    pub predicate: P,
    _marker: PhantomData<fn(&REF)>,
}
impl<'src, P, REF: ?Sized> Matches<P, REF> {
    /// Constructs a predicate using the given closure.
    /// For the common cases of unconditional acceptance or rejection,
    /// see [`Matches::always`] and [`Matches::never`].
    ///
    /// # Note on Type Inference
    ///
    /// The type of `I` *must* be supplied at the callsite.
    /// Type inference fails otherwise when used directly in `just` combinators.
    ///
    /// ```
    /// # use biparse::input::Matches;
    /// use rowan::SyntaxKind;
    /// // Accepts any `char` that is whitespace.
    /// let _ = Matches::new::<str>(SyntaxKind(0), |ch| (*ch).is_whitespace());
    /// ```
    pub fn new<I>(kind: impl Into<SyntaxKind>, predicate: P) -> Self
    where
        I: Input + ?Sized + 'src,
        I::Token<'src>: Borrow<REF>,
        P: Fn(&REF) -> bool,
    {
        Matches {
            kind: kind.into(),
            predicate,
            _marker: PhantomData,
        }
    }
}
impl<'src, T> Matches<fn(&T) -> bool, T> {
    /// Constructs a predicate that unconditionally accepts any token in some input `I`.
    /// For unconditional rejection, see [`Matches::never`].
    ///
    /// # Note on Type Inference
    ///
    /// The type of `I` *must* be supplied at the callsite.
    /// Type inference fails otherwise when used directly in `just` combinators.
    ///
    /// ```
    /// # use biparse::input::Matches;
    /// use rowan::SyntaxKind;
    /// // Unconditionally accepts any `char` token from a string input.
    /// let _ = Matches::always::<str>(SyntaxKind(0));
    /// ```
    pub fn always<I>(kind: impl Into<SyntaxKind>) -> Self
    where
        I: Input<Token<'src> = T> + ?Sized + 'src,
    {
        Matches {
            kind: kind.into(),
            predicate: |_| true,
            _marker: PhantomData,
        }
    }
    /// Constructs a predicate that unconditionally *rejects* any token in some input `I`.
    /// For unconditional acceptance, see [`Matches::always`].
    ///
    /// # Note on Type Inference
    ///
    /// The type of `I` *must* be supplied at the callsite.
    /// Type inference fails otherwise when used directly in `just` combinators.
    ///
    /// ```
    /// # use biparse::input::Matches;
    /// use rowan::SyntaxKind;
    /// // Unconditionally rejects any `char` token from a string input.
    /// let _ = Matches::never::<str>(SyntaxKind(0));
    /// ```
    pub fn never<I>(kind: impl Into<SyntaxKind>) -> Self
    where
        I: Input<Token<'src> = T> + ?Sized + 'src,
    {
        Matches {
            kind: kind.into(),
            predicate: |_| false,
            _marker: PhantomData,
        }
    }
}

impl<'src, P, REF: ?Sized, I: Input + ?Sized> Pattern<'src, I> for Matches<P, REF>
where
    I: 'src,
    I::Token<'src>: Borrow<REF>,
    P: Fn(&REF) -> bool,
{
    type Payload
        = I::Token<'src>
    where
        I: 'src;

    fn matches_at(
        &self,
        input: &'src I,
        cursor: <I as Input>::Cursor,
    ) -> PatternMatchResult<'src, Self, I> {
        let Some(item) = input.peek(cursor) else {
            return Err(Some(cursor));
        };
        if (self.predicate)(<I::Token<'src> as Borrow<REF>>::borrow(&item.token)) {
            Ok(item.into_match_info(self.kind))
        } else {
            Err(Some(cursor))
        }
    }

    fn hint(&self) -> ParseHint {
        ParseHint::Opaque
    }
}
