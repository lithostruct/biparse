# Parser Combinator Listing

This page is an exhaustive listing of all currently available parser combinators, roughly categorized based on their role.  
This page may evolve as new standalone or compositions of combinators are added to Biparse.

**General Note:**
- Failure is considered to be speculative ([`ParseOutcome::Speculative`]) unless mentioned otherwise.
- Generic parameters `'src`, `I`, `A`, and `E` correspond to that present for the `Self : Parser<'src, I, A, E>` implementation from which [`ParserExt`] method chaining extends from.
  `B` may be used to refer to a parser implementor other than `self` producing a distinct payload type.

## Blanket Implementors

| Name          | Notes |
|---------------|-------|
| [Reference (`&`)](primitive@reference) | |
| [`Box`] | Constructible via [`.boxed()`](ParserExt::boxed) |
| [`Rc`](std::rc::Rc) | Constructible via [`.shared()`](ParserExt::shared) |
| [`Arc`](std::sync::Arc) | |

## Primitives and Leaf Combinators

| Name | Description | Notes |
|------|------------|-------|
| [`success`] | Succeeds unconditionally, producing [`()`](primitive@unit). | |
| [`fail`] | Fails unconditionally, as a [`ParseOutcome::Speculative`] failure. | Payload type `A` is unconstrained and must be specified. Can be any type. |
| [`fail_with`] | [`fail`], with a user-supplied failure message. | Same as above. |
| [`end`] | Succeeds if the end of input is reached, producing [`()`](primitive@unit); fails otherwise. | |
| [`just`] | Succeeds if the provided pattern matches with the input at the current cursor.<br>Payload produced depends on patten type. | Pattern type must be compatible with input `I`; see [`Pattern`] and [`Input`] documentation, [`Input` implementor comparisons](../input_comparison/index.md). |

## Composite Combinators

### Sequencing

| Name | Description | Notes |
|------|-------------|-------|
| [`then`](ParserExt::then) | Binary sequencing of two constituents, producing [`(A, B)`](primitive@tuple). | Chaining produces left-nested 2-tuples. |
| [`ignore_then`](ParserExt::ignore_then) | Binary sequencing, discarding the first constituent's payload. | |
| [`then_ignore`](ParserExt::then_ignore) | Binary sequencing, discarding the second constituent's payload. | |
| [`delimited_by`](ParserExt::delimited_by) | Bracket delimiters for a prefix and suffix.<br>Delimiter payloads discarded. | |

### Alternation

| Name | Description | Notes |
|------|-------------|-------|
| [`or`](ParserExt::or) | Binary ordered choice; try first, then second. | Constituents *must* produce the same type. |
| [`either_or`](ParserExt::either_or) | Binary ordered choice with heterogeneous types, producing [`Either<A, B>`]. | Constituents need not produce the same type.<br>Chaining produces left-nested [`Either`] values. |
| [`or_default`](ParserExt::or_default) | Binary ordered choice: self, or succeeds without advancing input, producing the default value of `A`. | `A` must implement [`Default`]. |
| [`optional`](ParserExt::optional) | Binary ordered choice: self, or succeeds without advancing input, producing [`Option<A>`]. | |

### Repetition

**Category Notes:** Inner parser(s) must advance input unless specified; [`ParseOutcome::Fatal`] failure produced otherwise.

| Name | Description | Notes |
|------|-------------|-------|
| [`repeat_by`](ParserExt::repeat_by) | Repeats the inner parser by the amount described by the [`std::ops::RangeBounds<usize>`] implementor, producing [`Vec<A>`]. | *Panics* for uninhabited range bounds; see documentation. |
| [`repeat`](ParserExt::repeat) | Repeats *exactly* `n` times, producing [`Vec<A>`] of length `n`. | |
| [`many`](ParserExt::many) | Repeats zero or more times, producing [`Vec<A>`]. | |
| [`some`](ParserExt::some) | Repeats *one* or more times, producing non-empty [`Vec<A>`]. | |
| [`separated_by`](ParserExt::separated_by) | Repeats zero or more times, with separators in between.<br>Produces [`Vec<A>`]; separator payloads discarded. | [W3C-EBNF]:<br>`(self (separator self)*)?` |
| [`separated_by1`](ParserExt::separated_by1) | Repeats *one* or more times, with separators in between.<br>Produces non-empty [`Vec<A>`]; separator payloads discarded. | [W3C-EBNF]:<br>`self (separator self)*` |

## Transformation Combinators

| Name | Description | Notes |
|------|-------------|-------|
| [`map`](ParserExt::map) | Applies the payload value to the supplied closure. | |
| [`ignore`](ParserExt::ignore) | Discards the payload value. | |
| [`into_owned`](ParserIntoOwnedExt::into_owned) | Calls [`ToOwned::to_owned`] on a reference-type payload. | Associated trait distinct from [`ParserExt`]; brought into scope by [`prelude`]. |
| [`try_map`](ParserExt::try_map) | Attempts fallible conversion of the payload; produces [`ParseOutcome::Committed`] on failure. | Error type must implement [`Into<E::FailurePayload>`] for [`ParseEnvironment`] `E` used. |
| [`node`](ParserExt::node) | Attaches a node of the supplied kind onto the existing CST forest. | Trivia nodes and tokens excluded from attachment, as identified by [`Input::skipped_trivia_kind`];<br>if the current forest consist solely of trivia, prepends at the left of the existing forest. |
| [`named`](ParserExt::named) | [`node`](ParserExt::node), with a user-supplied name for better failure diagnostics. | Same as above. |
| [`associate`](ParserExt::associate) | Produces a unique `Id` value, recorded in the CST and supplied to a user-defined closure for AST embedding.<br>AST-CST correspondence. | `Id` produced from [`E::PrimarySupply`](ParseEnvironment::PrimarySupply) for [`ParseEnvironment`] `E`; see [`IdSupply`](cst::IdSupply) documentation. |

## Commitment and Recovery Combinators

| Name | Description | Notes |
|------|-------------|-------|
| [`commit`](ParserExt::commit) | Promotes speculative failure into [`ParseOutcome::Committed`] failure. | Committed failures follow exception-like semantics; unwinds the parsing stack until explicitly handled. |
| [`then_commit_to`](ParserExt::then_commit_to) | Commits to the following continuation. | Equivalent to `self.then(continuation.commit())`. |
| [`fatal`](ParserExt::fatal) | Promotes any failure into [`ParseOutcome::Fatal`] failure. | Fatal failures are unrecoverable. |
| [`recover`](ParserExt::recover) | Recovers from a [`ParseOutcome::Committed`] failure via the given recovery parser, producing an AST value embeddable with a unique `Id` value on success. | `Id` produced from [`E::SecondarySupply`](ParseEnvironment::SecondarySupply) for [`ParseEnvironment`] `E`; see [`IdSupply`](cst::IdSupply) documentation.<br>Failure during recovery resumes propagation of the initial failure. |

## Recursive Combinators

**Category Notes:**
- Parser payload produced must be [`Clone`] and `'static`.
- Unbounded recursion produces [`ParseOutcome::Fatal`] failure.

| Name | Description | Notes |
|------|-------------|-------|
| [`Recursive::new`] | Constructs a self-recursive parser via a fixpoint closure. | |
| [`Recursive::new_as`] | [`Recursive::new`], with a user-supplied name for better failure diagnostics. | |
| [`Recursive::declare`] | Declares an owning parser handle, to be later defined. | Undefined parsers produce [`ParseOutcome::Fatal`] failure on parse. |
| [`Recursive::declare_as`] | [`Recursive::declare`], with a user-supplied name for better failure diagnostics. | Same as above. |
| [`Recursive::define`] | Defines a previously-declared parser handle using the given [`Parser`] object. | Parser must be undefined and strongly owned; *panics* otherwise.<br>Strong cycles prevent deallocation; see documentation and [`Recursive::weaken`] for workarounds. |
| [`Recursive::weaken`] | Weakens an owning handle to be non-owning. | Dropped parsers produce [`ParseOutcome::Fatal`] failure on parse. |

[W3C-EBNF]: https://www.w3.org/TR/2008/REC-xml-20081126/#sec-notation