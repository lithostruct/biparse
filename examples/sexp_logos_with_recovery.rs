//! Simple symbolic expression parser using [`SkippingStr`], with balanced delimiter recovery.

use biparse::{cst::IdSupply, input::Matches, prelude::*};
use derive_more::Display;
use logos::Logos;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Logos)]
#[repr(u16)]
#[logos(skip(r"[\s]+"))]
enum Kind {
    // Terminals.
    Whitespace = 0,
    #[token("(")]
    LeftParen,
    #[token(")")]
    RightParen,
    #[regex("[a-zA-Z0-9_-]+")]
    Atom,

    // Non-terminals
    List,
    Skipped,
    Error,
    Root,
}
impl rowan::Language for Kind {
    type Kind = Self;
    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        match raw.0 {
            0 => Kind::Whitespace,
            1 => Kind::LeftParen,
            2 => Kind::RightParen,
            3 => Kind::Atom,
            4 => Kind::List,
            5 => Kind::Skipped,
            6 => Kind::Error,
            7 => Kind::Root,
            _ => unreachable!(),
        }
    }
    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(match kind {
            Kind::Whitespace => 0,
            Kind::LeftParen => 1,
            Kind::RightParen => 2,
            Kind::Atom => 3,
            Kind::List => 4,
            Kind::Skipped => 5,
            Kind::Error => 6,
            Kind::Root => 7,
        })
    }
}
#[allow(clippy::from_over_into)]
impl Into<rowan::SyntaxKind> for Kind {
    fn into(self) -> rowan::SyntaxKind {
        <Kind as rowan::Language>::kind_to_raw(self)
    }
}

#[derive(Debug, Clone, Display, PartialEq, Eq)]
enum SExp {
    #[display("{}", _0)]
    Atom(String),
    #[display("({})", _0.iter().map(|elem| elem.to_string()).collect::<Vec<String>>().join(" "))]
    List(Vec<SExp>),
    #[display("<hole>")]
    Hole(usize),
}

fn sexp_parser<'source, 'parse, E: ParseEnvironment>()
-> impl Parser<'parse, LexerStream<'source, Kind>, SExp, E>
where
    'source: 'parse,
    E::SecondarySupply: IdSupply<Id = usize>,
{
    let atom = just::<'parse, LexerStream<'source, Kind>, E, _>(WithText(Kind::Atom));

    let balanced_parens_recovery: Recursive<dyn Parser<'_, LexerStream<'_, Kind>, (), _>> =
        Recursive::new(|this| {
            just(Kind::LeftParen)
                .then(this)
                .ignore()
                .or(just(Matches::new::<LexerStream<'source, Kind>>(
                    Kind::Skipped,
                    |token| !matches!(token, Ok(Kind::RightParen)),
                ))
                .ignore())
                .many()
                .then(just(Kind::RightParen))
                .ignore()
        });

    Recursive::new(|sexp| {
        atom.map(|(_kind, s)| SExp::Atom(s.to_owned()))
            .named("atom", Kind::Atom)
            .or(just(Kind::LeftParen)
                .ignore_then(sexp.many().map(SExp::List))
                .then_ignore(just(Kind::RightParen).commit())
                .named("list", Kind::List)
                .recover(
                    balanced_parens_recovery,
                    |id, ()| SExp::Hole(id),
                    Kind::Error,
                ))
    })
    .commit()
    .then_ignore(end())
    .commit()
    .recover(
        just(Matches::always::<LexerStream<'source, Kind>>(Kind::Skipped)),
        |id, _| SExp::Hole(id),
        Kind::Error,
    )
}

#[test]
fn sample_test() {
    use expect_test::expect;
    let input = LexerStream::new_via_debug("(head (!ERROR ()) resume)", Kind::Whitespace);
    let result = sexp_parser::<environment::Rich>().parse_all(&input);
    let artifact = match result {
        Ok(inner) => inner,
        Err(terminal) => {
            panic!(
                "expected recovery, encountered error:\n{}",
                terminal.terminating
            );
        }
    };

    assert_eq!(
        *artifact.ast_only(),
        SExp::List(vec![
            SExp::Atom("head".to_string()),
            SExp::Hole(0),
            SExp::Atom("resume".to_string()),
        ])
    );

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

    assert_eq!(artifact.diagnostics().len(), 1);
}

fn repl() {
    use std::io::Write;
    let stdin = std::io::stdin();
    println!("{} REPL:\n(to exit, type ':exit')", module_path!());
    loop {
        let mut source = String::new();
        print!("> ");
        let _ = std::io::stdout().flush();
        match stdin.read_line(&mut source) {
            Ok(_) => {
                if source.trim_end() == ":exit" {
                    return;
                }
                let input = LexerStream::new_via_debug(&source, Kind::Whitespace);
                let result = sexp_parser::<environment::Rich>().parse_all(&input);
                match result {
                    Ok(value) => {
                        let (sexp, diagnostics) = value.into_ast();
                        println!("parsed: {}", sexp);
                        println!(
                            "diagnostics:\n- {}",
                            diagnostics
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<String>>()
                                .join("\n- ")
                        );
                    }
                    Err(error) => println!("error: {}", error.terminating),
                };
            }
            Err(_) => println!("error: input cannot be read as valid UTF-8"),
        }
    }
}

fn main() {
    repl();
}
