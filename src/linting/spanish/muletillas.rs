use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Span, Token, TokenKind, TokenStringExt};

#[derive(Clone, Copy)]
enum Context {
    /// The expression is a filler wherever it appears.
    Any,
    /// The expression is a filler only at the beginning of a sentence.
    Start,
    /// The expression is a filler only when it is not at the beginning of a
    /// sentence, where it can introduce a genuine reformulation.
    NotStart,
    /// The expression is a filler at the beginning of a sentence and is
    /// followed by a comma.
    StartComma,
    /// The expression is a filler only when followed by a comma.
    Comma,
}

struct Muletilla {
    words: &'static [&'static str],
    context: Context,
}

/// Common Spanish filler words and expressions.
///
/// Ambiguous words such as `este`, `tipo`, or `entonces` are deliberately
/// omitted; they are too often legitimate to flag without deeper context.
static MULETILLAS: &[Muletilla] = &[
    Muletilla {
        words: &["la", "verdad", "es", "que"],
        context: Context::Any,
    },
    Muletilla {
        words: &["de", "alguna", "manera"],
        context: Context::Any,
    },
    Muletilla {
        words: &["en", "cierto", "modo"],
        context: Context::Any,
    },
    Muletilla {
        words: &["de", "hecho"],
        context: Context::Any,
    },
    Muletilla {
        words: &["o", "sea"],
        context: Context::NotStart,
    },
    Muletilla {
        words: &["en", "plan"],
        context: Context::Any,
    },
    Muletilla {
        words: &["es", "que"],
        context: Context::Start,
    },
    Muletilla {
        words: &["a", "ver"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["digamos"],
        context: Context::Comma,
    },
    Muletilla {
        words: &["bueno"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["hombre"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["mira"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["oye"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["total"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["vamos"],
        context: Context::StartComma,
    },
    Muletilla {
        words: &["eh"],
        context: Context::Comma,
    },
    Muletilla {
        words: &["mmm"],
        context: Context::Any,
    },
    Muletilla {
        words: &["pues"],
        context: Context::Start,
    },
];

/// Flags common Spanish filler expressions (muletillas) and suggests removing them.
pub struct SpanishMuletillas;

impl SpanishMuletillas {
    fn word_is(token: &Token, source: &[char], expected: &str) -> bool {
        matches!(token.kind, TokenKind::Word(_))
            && token.get_ch(source).to_lower().as_ref().eq_str(expected)
    }

    fn match_end(tokens: &[Token], start: usize, words: &[&str], source: &[char]) -> Option<usize> {
        if !Self::word_is(tokens.get(start)?, source, words[0]) {
            return None;
        }

        let mut index = start;
        for word in &words[1..] {
            let space = tokens.get(index + 1)?;
            if !matches!(space.kind, TokenKind::Space(_)) {
                return None;
            }

            index += 2;
            if !Self::word_is(tokens.get(index)?, source, word) {
                return None;
            }
        }

        Some(index + 1)
    }

    fn context_matches(tokens: &[Token], start: usize, end: usize, context: Context) -> bool {
        let at_start = tokens[..start]
            .iter()
            .all(|token| token.kind.is_whitespace());
        let next_significant = (end..tokens.len()).find(|&i| !tokens[i].kind.is_whitespace());
        let followed_by_comma = next_significant
            .map(|i| tokens[i].kind.is_comma())
            .unwrap_or(false);

        match context {
            Context::Any => true,
            Context::Start => at_start,
            Context::NotStart => !at_start,
            Context::StartComma => at_start && followed_by_comma,
            Context::Comma => followed_by_comma,
        }
    }

    fn removal_span(tokens: &[Token], start: usize, end: usize) -> Span<char> {
        let mut span_start = tokens[start].span.start;
        let mut span_end = tokens[end - 1].span.end;

        let previous_significant = tokens[..start]
            .iter()
            .rposition(|token| !token.kind.is_whitespace());
        let has_previous_comma = previous_significant
            .map(|i| tokens[i].kind.is_comma())
            .unwrap_or(false);

        if let Some(previous) = previous_significant.filter(|_| has_previous_comma) {
            span_start = tokens[previous].span.start;
        }

        let next_significant = (end..tokens.len()).find(|&i| !tokens[i].kind.is_whitespace());
        if !has_previous_comma
            && next_significant
                .map(|i| tokens[i].kind.is_comma())
                .unwrap_or(false)
        {
            let comma = next_significant.unwrap();
            span_end = tokens[comma].span.end;
            if let Some(next) = tokens.get(comma + 1)
                && next.kind.is_whitespace()
            {
                span_end = next.span.end;
            }
        } else if !has_previous_comma
            && let Some(next) = tokens.get(end)
            && next.kind.is_whitespace()
        {
            span_end = next.span.end;
        }

        Span::new(span_start, span_end)
    }
}

impl Linter for SpanishMuletillas {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            for start in 0..sentence.len() {
                for muletilla in MULETILLAS {
                    let Some(end) = Self::match_end(sentence, start, muletilla.words, source)
                    else {
                        continue;
                    };

                    if !Self::context_matches(sentence, start, end, muletilla.context) {
                        continue;
                    }

                    let span = Self::removal_span(sentence, start, end);
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Style,
                        suggestions: vec![Suggestion::Remove],
                        message: "Es una muletilla; se puede eliminar.".to_owned(),
                        priority: 31,
                    });
                    break;
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala muletillas frecuentes como `o sea`, `de hecho`, `es que` o `pues`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMuletillas;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn removes_o_sea() {
        assert_suggestion_result(
            "No vino, o sea, se quedó.",
            SpanishMuletillas,
            "No vino, se quedó.",
        );
    }

    #[test]
    fn removes_de_hecho() {
        assert_suggestion_result(
            "Lo hizo de hecho rápido.",
            SpanishMuletillas,
            "Lo hizo rápido.",
        );
    }

    #[test]
    fn removes_en_plan() {
        assert_suggestion_result(
            "Lo hizo en plan rápido.",
            SpanishMuletillas,
            "Lo hizo rápido.",
        );
    }

    #[test]
    fn removes_es_que_at_start() {
        assert_suggestion_result("Es que no puedo.", SpanishMuletillas, "no puedo.");
    }

    #[test]
    fn removes_pues_at_start() {
        assert_suggestion_result("Pues no puedo.", SpanishMuletillas, "no puedo.");
    }

    #[test]
    fn removes_bueno_at_start() {
        assert_suggestion_result("Bueno, no lo sé.", SpanishMuletillas, "no lo sé.");
    }

    #[test]
    fn removes_mira_at_start() {
        assert_suggestion_result("Mira, no puedo.", SpanishMuletillas, "no puedo.");
    }

    #[test]
    fn removes_oye_at_start() {
        assert_suggestion_result("Oye, ven aquí.", SpanishMuletillas, "ven aquí.");
    }

    #[test]
    fn removes_hombre_at_start() {
        assert_suggestion_result("Hombre, no exageres.", SpanishMuletillas, "no exageres.");
    }

    #[test]
    fn removes_total_at_start() {
        assert_suggestion_result("Total, no vino.", SpanishMuletillas, "no vino.");
    }

    #[test]
    fn removes_vamos_at_start() {
        assert_suggestion_result("Vamos, no es grave.", SpanishMuletillas, "no es grave.");
    }

    #[test]
    fn removes_la_verdad_es_que() {
        assert_suggestion_result("La verdad es que no lo sé.", SpanishMuletillas, "no lo sé.");
    }

    #[test]
    fn removes_de_alguna_manera() {
        assert_suggestion_result(
            "De alguna manera, lo logró.",
            SpanishMuletillas,
            "lo logró.",
        );
    }

    #[test]
    fn removes_en_cierto_modo() {
        assert_suggestion_result(
            "En cierto modo, es cierto.",
            SpanishMuletillas,
            "es cierto.",
        );
    }

    #[test]
    fn removes_a_ver() {
        assert_suggestion_result("A ver, escúchame.", SpanishMuletillas, "escúchame.");
    }

    #[test]
    fn removes_digamos() {
        assert_suggestion_result(
            "Digamos, no es perfecto.",
            SpanishMuletillas,
            "no es perfecto.",
        );
    }

    #[test]
    fn removes_eh() {
        assert_suggestion_result("Eh, no sé.", SpanishMuletillas, "no sé.");
    }

    #[test]
    fn removes_mmm() {
        assert_suggestion_result("Mmm, qué raro.", SpanishMuletillas, "qué raro.");
    }

    #[test]
    fn removes_phrase_after_comma() {
        assert_suggestion_result(
            "El plan, la verdad es que funciona.",
            SpanishMuletillas,
            "El plan funciona.",
        );
    }

    #[test]
    fn does_not_flag_es_que_mid_sentence() {
        assert_lint_count("El problema es que llueve.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_bueno_as_adjective() {
        assert_lint_count("Bueno es el que gana.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_mira_as_verb() {
        assert_lint_count("Mira la luna.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_oye_as_verb() {
        assert_lint_count("Oye la canción.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_vamos_as_verb() {
        assert_lint_count("Vamos a la playa.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_a_ver_without_comma() {
        assert_lint_count("A ver el partido.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_o_sea_at_start() {
        assert_lint_count("O sea, no vino.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_la_verdad_as_noun() {
        assert_lint_count("La verdad importa.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_hechos_as_noun() {
        assert_lint_count("De hechos históricos hablamos.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_digamos_as_verb() {
        assert_lint_count("Digamos la verdad.", SpanishMuletillas, 0);
    }

    #[test]
    fn does_not_flag_total_as_noun() {
        assert_lint_count("Total de ventas.", SpanishMuletillas, 0);
    }
}
