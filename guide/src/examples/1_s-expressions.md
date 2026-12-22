# S-expressions

*Let’s parse simple sexps!*

An S-expression consists of an atom or a nested ordered list of symbolic expression children. Let's assume that we only admit alphanumeric identifiers with underscores and dashes as atoms for now.

```rust
##[derive(Debug, Clone, PartialEq, Eq)]
pub enum SExp {
    Atom(String),
    List(Vec<SExp>),
}
```

Written as [W3C-flavoured Extended Backus–Naur form](https://www.w3.org/TR/2008/REC-xml-20081126/#sec-notation) (EBNF), it may look something like this:

```text
sexp ::= atom | '(' sexp* ')'
atom ::= [a_zA-Z0-9_-]+
```

Simple and straightforward! We'll read off of this when writing the parsers later.

## Groundwork


### `Input` Selection

A parser needs a specific input type. Which type should be selected is largely dependent on its treatment of whitespace.

While whitespace is used to separate different items, it is ultimately not considered important to the syntax of S-expressions. Hence, there are a couple of options here regarding which [`Input`] type to select:
- Use [`str`], with explicit matching on optional whitespace and discarding.
- Use [`LexerStream`], which requires defining a [`logos::Logos`] grammar.  
  This can be done when lexing of tokens are globally unambiguous, which is the case here.
- Use [`SkippingStr`](input::skipping_str::SkippingStr), which lets us use familiar [`str`] matching while implicitly skipping whitespace.  
  The [typical footguns](../input_comparison/3_input_skippingstr.md#tradeoffs) with this type don't apply here,
  since no syntactic construct *uses* whitespace.

We'll go through this example with `SkippingStr` first. Later, we'll see how this can be done with `LexerStream` as well.

### CST Kinds

Since we need to think about CST materialization, let's define our own set of syntax kinds.

```rust
##[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
##[repr(u16)]
enum Kind {
    // Terminals.
    Whitespace = 0,
    LeftParen,
    RightParen,
    Atom,

    // Non-terminals
    List,
    Root,
}
```
Our custom kinds should implement[`Into<rowan::SyntaxKind>`], and optionally [`rowan::Language`]. You would typically use [`num_derive`](https://docs.rs/num-derive/latest/num_derive/) for this purpose (or `unsafe` code, for that matter), but since this example is so minimal I'll just pattern match on all the variants:

<details>
<summary><i>Click to expand.</i></summary>

```rust
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
# #[repr(u16)]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     LeftParen,
#     RightParen,
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
#
impl rowan::Language for Kind {
    type Kind = Self;
    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        match raw.0 {
            0 => Kind::Whitespace,
            1 => Kind::LeftParen,
            2 => Kind::RightParen,
            3 => Kind::Atom,
            4 => Kind::List,
            5 => Kind::Root,
            _ => unreachable!(),
        }
    }
    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(
            match kind {
                Kind::Whitespace => 0,
                Kind::LeftParen => 1,
                Kind::RightParen => 2,
                Kind::Atom => 3,
                Kind::List => 4,
                Kind::Root => 5,
            }
        )
    }
}
impl Into<rowan::SyntaxKind> for Kind {
    fn into(self) -> rowan::SyntaxKind {
        <Kind as rowan::Language>::kind_to_raw(self)
    }
}
```

</details>

You may choose to use raw [`rowan::SyntaxKind`] values. In fact, that's pretty common within the test suite! However, it's easier to mess up the loose coupling between CST syntax kinds and patterns. Isolating this makes writing the parsing logic later clearer.

If you wish to use raw syntax kinds, Biparse provides [`cst::NoLang`], which is the idempotent [`rowan::Language`] implementation for kind [`rowan::SyntaxKind`].

### Limitations on Error Recovery

Biparse's notion of error recovery makes [panic-mode error recovery](https://www.geeksforgeeks.org/compiler-design/error-recovery-strategies-in-compiler-design/) easy, though error recovery for S-expressions comes with some complications.

We make the simplification for now that parsing of an S-expression makes no attempt at error recovery. All failures become terminating. [Later](#failure-recovery), we'll cover how failure recovery for S-expressions may be tackled.

## `SkippingStr` Implementation

### Step-by-Step Approach

The parser-producing function requires a lifetime on the borrow on the input, and the parse environment passed:

```rust
use biparse::{
    prelude::*,
    input::skipping_str::SkippingStr,
};
# 
# #[derive(Debug, Clone)]
# pub enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }

fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
    -> impl Parser<'parse, SkippingStr<'source>, SExp, E>
where 'source : 'parse {
    # return success().map(|_| todo!());
    todo!()
}
```

Let's examine `atom` first. It is a terminal corresponding to a specific regex pattern. Fortunately, Biparse comes inbuilt with [`regex`] support! `atom` hence corresponds to:

```rust
# use biparse::{
#     prelude::*,
#     input::skipping_str::SkippingStr,
# };
# 
# #[derive(Debug, Clone)]
# pub enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }
#
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
# #[repr(u16)]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     LeftParen,
#     RightParen,
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
# impl rowan::Language for Kind {
#     type Kind = Self;
#     fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
#         match raw.0 {
#             0 => Kind::Whitespace,
#             1 => Kind::LeftParen,
#             2 => Kind::RightParen,
#             3 => Kind::Atom,
#             4 => Kind::List,
#             5 => Kind::Root,
#             _ => unreachable!(),
#         }
#     }
#     fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
#         rowan::SyntaxKind(
#             match kind {
#                 Kind::Whitespace => 0,
#                 Kind::LeftParen => 1,
#                 Kind::RightParen => 2,
#                 Kind::Atom => 3,
#                 Kind::List => 4,
#                 Kind::Root => 5,
#             }
#         )
#     }
# }
# impl Into<rowan::SyntaxKind> for Kind {
#     fn into(self) -> rowan::SyntaxKind {
#         <Kind as rowan::Language>::kind_to_raw(self)
#     }
# }
# fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
#     -> impl Parser<'parse, SkippingStr<'source>, SExp, E>
# where 'source : 'parse {
    # return success().map(|_| todo!());
let atom = just::<'parse, SkippingStr<'source>, E, _>(
    (Kind::Atom, regex::Regex::new("[a-zA-Z0-9_-]+").unwrap())
);
    # todo!()
# }
```

The `atom` parser currently produces a `&str` payload on success. Keep this in mind.

The root parser which we are returning corresponds to the `sexp` rule, which is recursive. Hence:
```rust
# use biparse::{
#     prelude::*,
#     input::skipping_str::SkippingStr,
# };
# 
# #[derive(Debug, Clone)]
# pub enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }
#
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
# #[repr(u16)]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     LeftParen,
#     RightParen,
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
# impl rowan::Language for Kind {
#     type Kind = Self;
#     fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
#         match raw.0 {
#             0 => Kind::Whitespace,
#             1 => Kind::LeftParen,
#             2 => Kind::RightParen,
#             3 => Kind::Atom,
#             4 => Kind::List,
#             5 => Kind::Root,
#             _ => unreachable!(),
#         }
#     }
#     fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
#         rowan::SyntaxKind(
#             match kind {
#                 Kind::Whitespace => 0,
#                 Kind::LeftParen => 1,
#                 Kind::RightParen => 2,
#                 Kind::Atom => 3,
#                 Kind::List => 4,
#                 Kind::Root => 5,
#             }
#         )
#     }
# }
# impl Into<rowan::SyntaxKind> for Kind {
#     fn into(self) -> rowan::SyntaxKind {
#         <Kind as rowan::Language>::kind_to_raw(self)
#     }
# }
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
    -> impl Parser<'parse, SkippingStr<'source>, SExp, E>
where 'source : 'parse {

    let atom = just::<'parse, SkippingStr<'source>, E, _>(
        (Kind::Atom, regex::Regex::new("[a-zA-Z0-9_-]+").unwrap())
    );
    # let _ : Recursive<dyn Parser<SkippingStr<'source>, SExp, E>> =
    Recursive::new(|sexp| {
        # return success().map(|_| todo!());
        todo!()
    })
    # ; return success().map(|_| todo!());
}
```

The base case of a symbolic expression is `atom`. To transform the `&str` payload into `SExp`, we chain `atom` to [`.into_owned()`](ParserIntoOwnedExt::into_owned) (producing a [`String`]),
then into [`.map(SExp::Atom)`](ParserExt::map) to produce our `SExp` value.

For the recursive case, we use the back edge provided in the closure (what we named as `sexp`). Delimiters are chained via [`.then()`](ParserExt::then) and friends, and [`sexp.many()`](ParserExt::many) produces the `Vec<SExp>` that `SExp::List` expects.

Hence:

```rust
# use biparse::{
#     prelude::*,
#     input::skipping_str::SkippingStr,
# };
# 
# #[derive(Debug, Clone)]
# pub enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }
#
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
# #[repr(u16)]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     LeftParen,
#     RightParen,
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
# impl rowan::Language for Kind {
#     type Kind = Self;
#     fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
#         match raw.0 {
#             0 => Kind::Whitespace,
#             1 => Kind::LeftParen,
#             2 => Kind::RightParen,
#             3 => Kind::Atom,
#             4 => Kind::List,
#             5 => Kind::Root,
#             _ => unreachable!(),
#         }
#     }
#     fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
#         rowan::SyntaxKind(
#             match kind {
#                 Kind::Whitespace => 0,
#                 Kind::LeftParen => 1,
#                 Kind::RightParen => 2,
#                 Kind::Atom => 3,
#                 Kind::List => 4,
#                 Kind::Root => 5,
#             }
#         )
#     }
# }
# impl Into<rowan::SyntaxKind> for Kind {
#     fn into(self) -> rowan::SyntaxKind {
#         <Kind as rowan::Language>::kind_to_raw(self)
#     }
# }
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
    -> impl Parser<'parse, SkippingStr<'source>, SExp, E>
where 'source : 'parse {

    let atom = just::<'parse, SkippingStr<'source>, E, _>(
        (Kind::Atom, regex::Regex::new("[a-zA-Z0-9_-]+").unwrap())
    );
    Recursive::new(|sexp|
        atom.into_owned().map(SExp::Atom)                 // <--- inserted:
        .or(
            just((Kind::LeftParen, '('))
            .ignore_then(
                sexp.many().map(SExp::List)
            ).then_ignore(just((Kind::RightParen, ')')))  // <--- end of insert
        )
    )
}
```

That's it for the AST component! For the CST component, we have the two distinct structures of atoms and list. All we really need to do is add [`node`](ParserExt::node) or [`named`](ParserExt::named) at appropriate boundaries:

```rust
# use biparse::{
#     prelude::*,
#     input::skipping_str::SkippingStr,
# };
# 
# #[derive(Debug, Clone)]
# pub enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }
#
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
# #[repr(u16)]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     LeftParen,
#     RightParen,
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
# impl rowan::Language for Kind {
#     type Kind = Self;
#     fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
#         match raw.0 {
#             0 => Kind::Whitespace,
#             1 => Kind::LeftParen,
#             2 => Kind::RightParen,
#             3 => Kind::Atom,
#             4 => Kind::List,
#             5 => Kind::Root,
#             _ => unreachable!(),
#         }
#     }
#     fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
#         rowan::SyntaxKind(
#             match kind {
#                 Kind::Whitespace => 0,
#                 Kind::LeftParen => 1,
#                 Kind::RightParen => 2,
#                 Kind::Atom => 3,
#                 Kind::List => 4,
#                 Kind::Root => 5,
#             }
#         )
#     }
# }
# impl Into<rowan::SyntaxKind> for Kind {
#     fn into(self) -> rowan::SyntaxKind {
#         <Kind as rowan::Language>::kind_to_raw(self)
#     }
# }
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
    -> impl Parser<'parse, SkippingStr<'source>, SExp, E>
where 'source : 'parse {

    let atom = just::<'parse, SkippingStr<'source>, E, _>(
        (Kind::Atom, regex::Regex::new("[a-zA-Z0-9_-]+").unwrap())
    );
    Recursive::new(|sexp|
        atom.into_owned().map(SExp::Atom)
            .named("atom", Kind::Atom)                    // <--- inserted.
        .or(
            just((Kind::LeftParen, '('))
            .ignore_then(
                sexp.many().map(SExp::List)
            ).then_ignore(just((Kind::RightParen, ')')))
            .named("list", Kind::List)                    // <--- inserted.
        )
    )
}
```

That's it!

### Testcase

We can now try out a parse, by constructing the whitespace-skipping input with `Kind::Whitespace` as the syntax kind of skipped trivia:

```rust,ignore
let input = SkippingStr::whitespace("((1) (2 3) (4 5 6))", Kind::Whitespace);
let result = sexp_parser::<environment::Rich>().parse_all(&input);
```

And unwrapping the artifact within (since we know our input `"((1) (2 3) (4 5 6))"` to be well-formed):

```rust,ignore
let artifact = result.expect("parse success");
```

The AST component is the `SExp` we constructed:

<details>
<summary><i>Click to expand.</i></summary>

```rust,ignore
assert_eq!(*artifact.ast_only(),
    SExp::List(vec![
        SExp::List(vec![
            SExp::Atom("1".to_string()),
        ]),
        SExp::List(vec![
            SExp::Atom("2".to_string()),
            SExp::Atom("3".to_string()),
        ]),
        SExp::List(vec![
            SExp::Atom("4".to_string()),
            SExp::Atom("5".to_string()),
            SExp::Atom("6".to_string()),
        ]),
    ])
);
```

</details>

And the CST component corresponds to the lossless tree. To enable `Debug`, we canonize the green tree with the `Kind::Root` we have saved up until now:

<details>
<summary><i>Click to expand.</i></summary>

```rust,ignore
use expect_test::expect;

let red_tree = artifact.cst().clone().canonize::<Kind>(Kind::Root);
expect![[r#"
    Root@0..19
        List@0..19
        LeftParen@0..1 "("
        List@1..4
            LeftParen@1..2 "("
            Atom@2..3
            Atom@2..3 "1"
            RightParen@3..4 ")"
        Whitespace@4..5 " "
        List@5..10
            LeftParen@5..6 "("
            Atom@6..7
            Atom@6..7 "2"
            Whitespace@7..8 " "
            Atom@8..9
            Atom@8..9 "3"
            RightParen@9..10 ")"
        Whitespace@10..11 " "
        List@11..18
            LeftParen@11..12 "("
            Atom@12..13
            Atom@12..13 "4"
            Whitespace@13..14 " "
            Atom@14..15
            Atom@14..15 "5"
            Whitespace@15..16 " "
            Atom@16..17
            Atom@16..17 "6"
            RightParen@17..18 ")"
        RightParen@18..19 ")"

"#]]
.assert_debug_eq(red_tree.tree());
```

</details>

## `LexerStream` Implementation

### What's Different?

The main difference required on our end to be able to use the full expressive power of [`logos`] is, well, [`logos::Logos`]. We need a type that can serve as lexer output, containing all of the distinct terminals that this input may contain.

Wouldn't you know it, that is exactly what `Kind` is! We simply need to derive [`logos::Logos`]:

```rust
##[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, logos::Logos)]
##[repr(u16)]
##[logos(skip(r"[\s]+"))]        // <--
enum Kind {
    // Terminals.
    Whitespace = 0,
    #[token("(")]               // <--
    LeftParen,
    #[token(")")]               // <--
    RightParen,
    #[regex("[a-zA-Z0-9_-]+")]  // <--
    Atom,

    // Non-terminals
    List,
    Root,
}
```

Note that the attribute for whitespace skipping is placed at the top of the enum, and `logos` itself does not construct this type. `Kind::Whitespace` is instead supplied to the wrapping [`LexerStream`] when constructed for any form of trivia skipped.

The main capability this unlocks for us is direct `Kind` matching (given [`Eq`] is implemented). Taking our previous `atom` example:

```rust,ignore
let atom = just::<'parse, SkippingStr<'source>, E, _>(
    (Kind::Atom, regex::Regex::new("[a-zA-Z0-9_-]+").unwrap())
);
```

We can narrow it down to:

```rust,ignore
let atom = just::<'parse, LexerStream<'source, Kind>, E, _>( WithText(Kind::Atom) );
```

Note that with this pattern form, there is now no way to mix up a [`rowan::SyntaxKind`] from its associated matching type. A `Kind::Atom` *must* correspond to an alphanumeric terminal. This is the biggest benefit and drawback of a global lexing pass.

[`WithText`] returns both the token kind matched and the underlying source string as [`(&Kind, &str)`](primitive@tuple). This means that the fragment within the `sexp` parser that transforms it into an `SExp` value must also be modified:

```rust
# use biparse::{
#     prelude::*,
#     input::skipping_str::SkippingStr,
# };
# use expect_test::expect;
# 
# #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, logos::Logos)]
# #[repr(u16)]
# #[logos(skip(r"[\s]+"))]
# enum Kind {
#     // Terminals.
#     Whitespace = 0,
#     #[token("(")]
#     LeftParen,
#     #[token(")")]
#     RightParen,
#     #[regex("[a-zA-Z0-9_-]+")]
#     Atom,
# 
#     // Non-terminals
#     List,
#     Root,
# }
# impl rowan::Language for Kind {
#     type Kind = Self;
#     fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
#         match raw.0 {
#             0 => Kind::Whitespace,
#             1 => Kind::LeftParen,
#             2 => Kind::RightParen,
#             3 => Kind::Atom,
#             4 => Kind::List,
#             5 => Kind::Root,
#             _ => unreachable!(),
#         }
#     }
#     fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
#         rowan::SyntaxKind(
#             match kind {
#                 Kind::Whitespace => 0,
#                 Kind::LeftParen => 1,
#                 Kind::RightParen => 2,
#                 Kind::Atom => 3,
#                 Kind::List => 4,
#                 Kind::Root => 5,
#             }
#         )
#     }
# }
# #[allow(clippy::from_over_into)]
# impl Into<rowan::SyntaxKind> for Kind {
#     fn into(self) -> rowan::SyntaxKind {
#         <Kind as rowan::Language>::kind_to_raw(self)
#     }
# }
# 
# #[derive(Debug, Clone, PartialEq, Eq)]
# enum SExp {
#     Atom(String),
#     List(Vec<SExp>),
# }
#
// Signature changed!
fn sexp_parser<'source, 'parse, E: ParseEnvironment>() -> impl Parser<'parse, LexerStream<'source, Kind>, SExp, E>
where 'source : 'parse {

    // changed!
    let atom =just::<'parse, LexerStream<'source, Kind>, E, _>(WithText(Kind::Atom));

    Recursive::new(|sexp|
        atom.map(|(_kind, s)| SExp::Atom(s.to_owned()))  // <-- changed!
            .named("atom", Kind::Atom)
        .or(
            just(Kind::LeftParen)                        // <-- simplified.
            .ignore_then(
                sexp.many().map(SExp::List)
            ).then_ignore(just(Kind::RightParen))        // <-- simplified.
            .named("list", Kind::List)
        )
    )
}
```

This parser behaves identically to that made by [`SkippingStr`](#skippingstr-implementation).

## Failure Recovery

This portion of the example covers a somewhat complicated facet of Biparse's error recovery with regards to bracket delimiters.

If you have a good idea why naive panic-mode recovery may result in undesired emergent interactions, you may skip to [here](#approach) for the implementation. We will continue to use the [`LexerStream`] implementation for convenience, but the following should be applicable for most [`Input`] types too.

### Why Should You Care?

Well, for one, that the above S-expression parser is in fact sufficient to parse a toy Lisp implementation.

Compilers and language servers don't tend to halt at the first syntax error produced. If possible, they will continue through the production and continue to parse the language, detecting as much syntax errors as possible while ensuring cascading failures resulting from malformed syntax are not falsely reported.

This will give a pretty good idea of how committed failure recovery works for Biparse.

### Is `)` a Synchronization Token?

Biparse's statelesss parsing makes panic-mode recovery work well *if* certain tokens are unambiguously safe synchronization points. Think of semicolons in a typical whitespace-insensitive programming language. That is not the case for S-expressions, which rely primarily on [bracket delimiters](https://en.wikipedia.org/wiki/Delimiter#Bracket_delimiters) via parentheses.

Consider the following example, which we'll be using as our test case for this section:
```text
(head (!ERROR ()) resume)
```

Upon reaching `!`, which is an unrecognized symbol, Biparse will fail. If we perform stateless synchronization up to the *first* closing parenthesis,
```text
(head (!ERROR ()) resume)
                ^ recovery success to here?
```

Despite the latter half of the top-level list item being well-formed, resuming parsing here will cause the next token yielded by the input to be `)`, immediately causing another failure. What we really want is for recovery to go pass the well-formed `()` pair to here (eliding whitespace):
```text
(head (!ERROR ()) resume)
                  ^ recovery success!
```

This means that:
- The error recovery strategy described here relies on balanced delimiters. We don't exactly have much else to go off of.
- The strategy needs to account for and ignore *well-balanced* parentheses pairs within the recovery region.
- Hence, parse failure is committed to *if and only if* a corresponding closing parenthesis is not found when producing a list.

### Approach

With the above section in mind, we add commitment to the closing delimiter of a list, the right parenthesis:

```rust,ignore
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
-> impl Parser<'parse, LexerStream<'source, Kind>, SExp, E>
where
    'source: 'parse,
{
    let atom = just::<'parse, LexerStream<'source, Kind>, E, _>(WithText(Kind::Atom));

    Recursive::new(|sexp| {
        atom.map(|(_kind, s)| SExp::Atom(s.to_owned()))
            .named("atom", Kind::Atom)
            .or(
                just(Kind::LeftParen)
                .ignore_then(sexp.many().map(SExp::List))
                .then_ignore(just(Kind::RightParen).commit())  // <-- committed!
                .named("list", Kind::List)
            )
    })
}
```

Right now, the committed failure will simply propagate outwards until it reaches the top level and becomes terminal. Let's handle it via [`recover`](ParserExt::recover):

```rust,ignore
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
-> impl Parser<'parse, LexerStream<'source, Kind>, SExp, E>
where
    'source: 'parse,
{
    let atom = just::<'parse, LexerStream<'source, Kind>, E, _>(WithText(Kind::Atom));

    Recursive::new(|sexp| {
        atom.map(|(_kind, s)| SExp::Atom(s.to_owned()))
            .named("atom", Kind::Atom)
            .or(
                just(Kind::LeftParen)
                .ignore_then(sexp.many().map(SExp::List))
                .then_ignore(just(Kind::RightParen).commit())
                .named("list", Kind::List)
                .recover(
                    /* with */,
                    /* closure */,
                    /* kind */,
                )
            )
    })
}
```

We'll add two more cases to our `Kind` corresponding to `Skipped` tokens during recovery and an `Error` production. We will also need a suitable AST value to recover this production *to*, so we'll also augment the AST type with `SExp::Hole`, which embeds the diagnostic `Id` value generated upon recovery.

These won't be shown explicitly here, but you can refer to the complete code in the examples folder of the crate repository. We fix the `Id` type to be `usize`, which materializes as a constraint on `E as ParseEnvironment` in the signature of the parser producer.

`closure` and `kind` are pretty self-explanatory. What is challenging is the recovery parser `with`. Let's pull it out into its own definition:

```rust,ignore
let balanced_parens_recovery = todo!()
```

The goal of balanced parentheses recovery is to recover up to and including the closing parenthesis corresponding to a previously consumed opening parenthesis. We'll be using `ignore()` liberally here, as we do not need to retain any of the AST payload that this parser produces (as `SExp::Hole` just stores the diagnostic `Id`).

A closing parenthesis may be after zero or more elements:
```rust,ignore
let balanced_parens_recovery =
    /* elem */
    .many()
    .then(just(Kind::RightParen))
    .ignore();
```

And elements can be either any token other than `(` or `)`:
```rust,ignore
let balanced_parens_recovery =
    /* list? */
    .or(
        just(Matches::new::<LexerStream<'source, Kind>>(
            Kind::Skipped,
            |token: &Result<&Kind, &()>| !matches!(token, Ok(Kind::RightParen)),
        ))
        .ignore()
    )
    .many()
    .then(just(Kind::RightParen))
    .ignore();
```

Or an opening parenthesis, followed by zero or more elements, followed by a closing parenthesis:
```rust,ignore
let balanced_parens_recovery =
    just(Kind::LeftParen)
        .then(/* elem* ')' */)
        .ignore()
    .or(
        just(Matches::new::<LexerStream<'source, Kind>>(
            Kind::Skipped,
            |token: &Result<&Kind, &()>| !matches!(token, Ok(Kind::RightParen)),
        ))
        .ignore()
    )
    .many()
    .then(just(Kind::RightParen))
    .ignore();
```

Come to think about it, isn't that part exactly what we're trying to define with `balanced_parens_recovery`?
```rust,ignore
let balanced_parens_recovery: Recursive<dyn Parser<'_, LexerStream<'_, Kind>, (), _>> =
    Recursive::new(|this|
        just(Kind::LeftParen)
            .then(this)
            .ignore()
        .or(
            just(Matches::new::<LexerStream<'source, Kind>>(
                Kind::Skipped,
                |token: &Result<&Kind, &()>| !matches!(token, Ok(Kind::RightParen)),
            ))
            .ignore()
        )
        .many()
        .then(just(Kind::RightParen))
        .ignore()
    );
```

There we have it, our balanced delimiter recovery strategy! Not exactly easy, but this is where the expressivity of recovery strategies shines.

We can now put it all together:

```rust,ignore
fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
-> impl Parser<'parse, LexerStream<'source, Kind>, SExp, E>
where
    'source: 'parse,
    E::ErrorSupply : IdSupply<Id = usize>,  // <-- new constraint!
{
    let atom = just::<'parse, LexerStream<'source, Kind>, E, _>(WithText(Kind::Atom));
    
    let balanced_parens_recovery: Recursive<dyn Parser<'_, LexerStream<'_, Kind>, (), _>> = 
    Recursive::new(|this|
        just(Kind::LeftParen)
            .then(this)
            .ignore()
        .or(
            just(Matches::new::<LexerStream<'source, Kind>>(
                Kind::Skipped,
                |token| !matches!(token, Ok(Kind::RightParen)),
            ))
            .ignore()
        )
        .many()
        .then(just(Kind::RightParen))
        .ignore()
    );

    Recursive::new(|sexp| {
        atom.map(|(_kind, s)| SExp::Atom(s.to_owned()))
            .named("atom", Kind::Atom)
            .or(just(Kind::LeftParen)
                .ignore_then(sexp.many().map(SExp::List))
                .then_ignore(just(Kind::RightParen).commit())
                .named("list", Kind::List)
                .recover(
                    balanced_parens_recovery,   // <-- filled!
                    |eid, ()| SExp::Hole(eid),
                    Kind::Error,
                )
            )
    })
}
```

### Testcase

**AST:**

<details>
<summary><i>Click to expand.</i></summary>

```rust,ignore
let input = LexerStream::new_via_debug("(head (!ERROR ()) resume)", Kind::Whitespace);
let result = sexp_parser::<environment::Rich>().parse_all(&input);
let artifact = result.expect("recovery success!");

assert_eq!(
    *artifact.ast_only(),
    SExp::List(vec![
        SExp::Atom("head".to_string()),
        SExp::Hole(0),
        SExp::Atom("resume".to_string()),
    ])
);
```

</details>

**CST:**

<details>
<summary><i>Click to expand.</i></summary>

```rust,ignore
use expect_test::expect;

let red_tree = artifact.cst().clone().canonize::<Kind>(Kind::Root);
expect![[r#"
    Root@0..25
        List@0..25
        LeftParen@0..1 "("
        Atom@1..5
            Atom@1..5 "head"
        Whitespace@5..6 " "
        Error@6..17
            LeftParen@6..7 "("
            Skipped@7..8 "!"
            Skipped@8..13 "ERROR"
            Whitespace@13..14 " "
            LeftParen@14..15 "("
            RightParen@15..16 ")"
            RightParen@16..17 ")"
        Whitespace@17..18 " "
        Atom@18..24
            Atom@18..24 "resume"
        RightParen@24..25 ")"

"#]]
.assert_debug_eq(red_tree.tree());
```

</details>