use crate::{Span, Token, patterns::WordSet};

use super::{Expr, SequenceExpr};

pub struct PronounBe {
    expr: SequenceExpr,
}

impl Default for PronounBe {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::default().then_any_of([
                Box::new(
                    SequenceExpr::default()
                        .then_subject_pronoun()
                        .t_ws()
                        .t_set(&["am", "are", "is", "was", "were"]),
                ) as Box<dyn Expr>,
                Box::new(WordSet::new(&[
                    "i'm", "we're", "you're", "he's", "she's", "it's", "they're",
                ])),
            ]),
        }
    }
}

impl Expr for PronounBe {
    fn run(&self, cursor: usize, toks: &[Token], src: &[char]) -> Option<Span<Token>> {
        if toks.is_empty() {
            return None;
        }

        self.expr.run(cursor, toks, src)
    }
}
