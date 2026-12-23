use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{is_noun, verb_agreement};
use crate::{CharStringExt, Dialect, Document, Punctuation, Span, TokenKind, TokenStringExt};

/// The typographic level of a quotation mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuoteStyle {
    /// Spanish primary quotes: `«…»`.
    Angle,
    /// Secondary quotes: `“…”` or ASCII `"…"`.
    Double,
    /// Tertiary quotes: `‘…’`.
    Single,
}

fn open_style(c: char) -> Option<QuoteStyle> {
    match c {
        '«' => Some(QuoteStyle::Angle),
        '“' | '"' => Some(QuoteStyle::Double),
        '‘' => Some(QuoteStyle::Single),
        _ => None,
    }
}

fn nested_markers(style: QuoteStyle) -> Option<(char, char)> {
    match style {
        QuoteStyle::Angle => Some(('“', '”')),
        QuoteStyle::Double => Some(('‘', '’')),
        QuoteStyle::Single => None,
    }
}

/// Flags a quotation nested inside another quotation that uses the same
/// typographic level, and suggests the next level down:
/// `«Dijo «hola»»` → `«Dijo “hola”»`.
pub struct SpanishQuoteHierarchy;

impl Linter for SpanishQuoteHierarchy {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let tokens: Vec<_> = document.tokens().collect();

        // Collect complete quote pairs as (open index, close index, style).
        let mut pairs = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            let TokenKind::Punctuation(Punctuation::Quote(quote)) = token.kind else {
                continue;
            };
            let Some(twin) = quote.twin_loc else {
                continue;
            };
            if twin <= index || twin >= tokens.len() {
                continue;
            }
            let Some(style) = open_style(source[token.span.start]) else {
                continue;
            };
            pairs.push((index, twin, style));
        }

        let mut lints = Vec::new();
        for &(open, close, style) in &pairs {
            let Some((inner_open, inner_close)) = nested_markers(style) else {
                continue;
            };

            // Find the tightest enclosing pair.
            let parent = pairs
                .iter()
                .filter(|&&(outer_open, outer_close, _)| outer_open < open && close < outer_close)
                .min_by_key(|&&(outer_open, outer_close, _)| outer_close - outer_open);

            let Some(&(_, _, parent_style)) = parent else {
                continue;
            };
            if parent_style != style {
                continue;
            }

            let mut replacement: Vec<char> =
                source[tokens[open].span.start..tokens[close].span.end].to_vec();
            let Some(first) = replacement.first_mut() else {
                continue;
            };
            *first = inner_open;
            let Some(last) = replacement.last_mut() else {
                continue;
            };
            *last = inner_close;

            lints.push(Lint {
                span: Span::new(tokens[open].span.start, tokens[close].span.end),
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::ReplaceWith(replacement)],
                message: "Las comillas anidadas deben usar el nivel tipográfico siguiente."
                    .to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Alterna los niveles de comillas en las citas anidadas: «… “…” …»."
    }
}

/// Removes spaces immediately inside Spanish angle quotes:
/// `« hola »` → `«hola»`.
pub struct SpanishAngleQuoteSpacing;

impl Linter for SpanishAngleQuoteSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for (index, c) in source.iter().enumerate() {
            if !matches!(c, '«' | '»') {
                continue;
            }

            let space_index = if *c == '«' {
                if source
                    .get(index + 1)
                    .is_some_and(|next| next.is_whitespace())
                {
                    Some(index + 1)
                } else {
                    None
                }
            } else if index > 0 && source[index - 1].is_whitespace() {
                Some(index - 1)
            } else {
                None
            };

            let Some(space_index) = space_index else {
                continue;
            };
            // A newline is a paragraph break rather than inner spacing.
            if source[space_index] == '\n' {
                continue;
            }

            lints.push(Lint {
                span: Span::new(space_index, space_index + 1),
                lint_kind: LintKind::Formatting,
                suggestions: vec![Suggestion::Remove],
                message: "No se deja espacio entre las comillas angulares y su contenido."
                    .to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Quita los espacios interiores de las comillas angulares: `« hola »` → `«hola»`."
    }
}

/// Removes inner spaces around an ellipsis in quotations and citations:
/// `« … »` → `«…»`, `[ … ]` → `[…]`.
pub struct SpanishEllipsisQuoteSpacing;

impl Linter for SpanishEllipsisQuoteSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for token in document.iter_ellipsiss() {
            // Space between an opening quote/bracket and the ellipsis.
            let mut start = token.span.start;
            while start > 0 && matches!(source[start - 1], ' ' | '\t') {
                start -= 1;
            }
            if start < token.span.start && start > 0 && matches!(source[start - 1], '«' | '“' | '[')
            {
                lints.push(Lint {
                    span: Span::new(start, token.span.start),
                    lint_kind: LintKind::Formatting,
                    suggestions: vec![Suggestion::Remove],
                    message: "No se deja espacio entre la apertura y los puntos suspensivos."
                        .to_owned(),
                    ..Default::default()
                });
            }

            // Space between the ellipsis and a closing quote/bracket.
            let mut end = token.span.end;
            while end < source.len() && matches!(source[end], ' ' | '\t') {
                end += 1;
            }
            if end > token.span.end && end < source.len() && matches!(source[end], '»' | '”' | ']')
            {
                lints.push(Lint {
                    span: Span::new(token.span.end, end),
                    lint_kind: LintKind::Formatting,
                    suggestions: vec![Suggestion::Remove],
                    message: "No se deja espacio entre los puntos suspensivos y el cierre."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Quita espacios interiores junto a puntos suspensivos en citas: `« … »` → `«…»`."
    }
}

/// Normalizes dialogue and parenthetical dashes:
/// `-- Hola` → `— Hola`, `Quiero - dijo - ir` → `Quiero — dijo — ir`.
pub struct SpanishDialogueDash;

impl Linter for SpanishDialogueDash {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();
        let tokens: Vec<_> = document.tokens().collect();

        for (index, token) in tokens.iter().enumerate() {
            if !matches!(token.kind, TokenKind::Punctuation(Punctuation::Hyphen)) {
                continue;
            }

            // Double hyphen used as a dash.
            if let Some(next) = tokens.get(index + 1)
                && matches!(next.kind, TokenKind::Punctuation(Punctuation::Hyphen))
                && token.span.end == next.span.start
            {
                lints.push(Lint {
                    span: Span::new(token.span.start, next.span.end),
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::ReplaceWith(vec!['—'])],
                    message: "El guion de diálogo se escribe con raya (—).".to_owned(),
                    ..Default::default()
                });
                continue;
            }

            // Spaced hyphen between two words: `palabra - palabra`.
            let before = source.get(token.span.start.wrapping_sub(1));
            let after = source.get(token.span.end);
            if !before.is_some_and(|c| c.is_whitespace())
                || !after.is_some_and(|c| c.is_whitespace())
            {
                continue;
            }
            let Some(prev_word_end) = token.span.start.checked_sub(2) else {
                continue;
            };
            let prev = source.get(prev_word_end);
            let next = source.get(token.span.end + 1);
            if prev.is_some_and(|c| c.is_alphabetic()) && next.is_some_and(|c| c.is_alphabetic()) {
                lints.push(Lint {
                    span: token.span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::ReplaceWith(vec!['—'])],
                    message: "El inciso se escribe con raya (—), no con guion.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Usa la raya (—) para diálogos e incisos: `-- Hola` → `— Hola`."
    }
}

/// Flags a comma separating two coordinated groups in a complex list and
/// suggests a semicolon.
///
/// Only fires on a sentence with at least three commas and two `y`
/// conjunctions, which keeps it away from ordinary enumerations.
pub struct SpanishComplexListSemicolon;

impl Linter for SpanishComplexListSemicolon {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let tokens: Vec<_> = sentence.iter().collect();
            let commas: Vec<usize> = tokens
                .iter()
                .enumerate()
                .filter_map(|(index, token)| {
                    (token.kind == TokenKind::Punctuation(Punctuation::Comma)).then_some(index)
                })
                .collect();
            if commas.len() < 3 {
                continue;
            }

            let conjunctions: Vec<usize> = tokens
                .iter()
                .enumerate()
                .filter_map(|(index, token)| {
                    (token.kind.is_word() && token.get_ch(source).eq_str("y")).then_some(index)
                })
                .collect();
            if conjunctions.len() < 2 {
                continue;
            }

            let first = conjunctions[0];
            let last = *conjunctions.last().unwrap();

            // A complex enumeration is a list of noun groups, not a long
            // sentence with several clauses and finite verbs.
            if tokens[first..=last]
                .iter()
                .any(|token| verb_agreement(token).is_some())
            {
                continue;
            }
            let Some(&comma) = commas.iter().find(|&&comma| {
                if !(first < comma && comma < last) {
                    return false;
                }
                let previous = tokens[..comma]
                    .iter()
                    .rev()
                    .find(|token| token.kind.is_word_like());
                let next = tokens[comma + 1..]
                    .iter()
                    .find(|token| token.kind.is_word_like());
                matches!(
                    (previous, next),
                    (Some(previous), Some(next)) if is_noun(previous) && is_noun(next)
                )
            }) else {
                continue;
            };

            lints.push(Lint {
                span: tokens[comma].span,
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::ReplaceWith(vec![';'])],
                message: "En una enumeración compleja, los grupos se separan con punto y coma."
                    .to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Separa con punto y coma los grupos de una enumeración compleja."
    }
}

/// Suggests the regionally preferred primary quotation marks for straight
/// ASCII quotes. Smart and angle quotes are always left alone, and the rule is
/// disabled by default.
pub struct SpanishQuoteStyle {
    primary: (char, char),
}

impl SpanishQuoteStyle {
    pub fn new(dialect: Dialect) -> Self {
        let primary = if dialect == Dialect::Spain {
            ('«', '»')
        } else {
            ('“', '”')
        };
        Self { primary }
    }
}

impl Default for SpanishQuoteStyle {
    fn default() -> Self {
        Self::new(Dialect::Spain)
    }
}

impl Linter for SpanishQuoteStyle {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        // Do not touch documents that already use typographic or angle quotes.
        if source
            .iter()
            .any(|c| matches!(c, '«' | '»' | '“' | '”' | '‘' | '’'))
        {
            return Vec::new();
        }

        let tokens: Vec<_> = document.tokens().collect();
        let mut lints = Vec::new();
        for (index, token) in tokens.iter().enumerate() {
            let TokenKind::Punctuation(Punctuation::Quote(quote)) = token.kind else {
                continue;
            };
            let Some(twin) = quote.twin_loc else {
                continue;
            };
            if twin <= index {
                continue;
            }
            let mut replacement: Vec<char> =
                source[token.span.start..tokens[twin].span.end].to_vec();
            let Some(first) = replacement.first_mut() else {
                continue;
            };
            *first = self.primary.0;
            let Some(last) = replacement.last_mut() else {
                continue;
            };
            *last = self.primary.1;

            lints.push(Lint {
                span: Span::new(token.span.start, tokens[twin].span.end),
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::ReplaceWith(replacement)],
                message: "Usa las comillas tipográficas preferidas en español.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Sustituye las comillas rectas por las comillas tipográficas de la variante."
    }
}

#[cfg(test)]
mod tests {
    use super::{
        SpanishAngleQuoteSpacing, SpanishComplexListSemicolon, SpanishDialogueDash,
        SpanishEllipsisQuoteSpacing, SpanishQuoteHierarchy, SpanishQuoteStyle,
    };
    use crate::Dialect;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn switches_nested_angle_quotes() {
        assert_suggestion_result(
            "Dijo: «Él me dijo «hola»».",
            SpanishQuoteHierarchy,
            "Dijo: «Él me dijo “hola”».",
        );
    }

    #[test]
    fn switches_nested_smart_quotes() {
        assert_suggestion_result(
            "Dijo: “Él me dijo “hola””.",
            SpanishQuoteHierarchy,
            "Dijo: “Él me dijo ‘hola’”.",
        );
    }

    #[test]
    fn no_lint_for_alternating_levels() {
        assert_lint_count("Dijo: «Él me dijo “hola”».", SpanishQuoteHierarchy, 0);
    }

    #[test]
    fn no_lint_for_single_quote_pair() {
        assert_lint_count("Dijo: «hola».", SpanishQuoteHierarchy, 0);
    }

    #[test]
    fn removes_angle_inner_space() {
        assert_suggestion_result("Dijo « hola ».", SpanishAngleQuoteSpacing, "Dijo «hola».");
    }

    #[test]
    fn removes_trailing_angle_space_only() {
        assert_suggestion_result("Dijo «hola ».", SpanishAngleQuoteSpacing, "Dijo «hola».");
    }

    #[test]
    fn no_lint_for_tight_angle_quotes() {
        assert_lint_count("Dijo «hola».", SpanishAngleQuoteSpacing, 0);
    }

    #[test]
    fn removes_space_after_ellipsis_in_quote() {
        assert_suggestion_result(
            "Dijo «No sé… ».",
            SpanishEllipsisQuoteSpacing,
            "Dijo «No sé…».",
        );
    }

    #[test]
    fn removes_space_around_ellipsis_in_citation() {
        assert_suggestion_result(
            "La cita [ … ] sigue.",
            SpanishEllipsisQuoteSpacing,
            "La cita […] sigue.",
        );
    }

    #[test]
    fn no_lint_for_tight_ellipsis_quote() {
        assert_lint_count("Dijo «No sé…».", SpanishEllipsisQuoteSpacing, 0);
    }

    #[test]
    fn converts_double_hyphen_dialogue() {
        assert_suggestion_result("-- Hola, dijo.", SpanishDialogueDash, "— Hola, dijo.");
    }

    #[test]
    fn converts_spaced_parenthetical_hyphen() {
        assert_suggestion_result(
            "Quiero - dijo - ir.",
            SpanishDialogueDash,
            "Quiero — dijo — ir.",
        );
    }

    #[test]
    fn no_lint_for_hyphenated_word() {
        assert_lint_count("Es un anti-virus.", SpanishDialogueDash, 0);
    }

    #[test]
    fn no_lint_for_subtraction() {
        assert_lint_count("Tengo 5 - 3 euros.", SpanishDialogueDash, 0);
    }

    #[test]
    fn uses_semicolon_between_complex_groups() {
        assert_suggestion_result(
            "Compré pan, leche y huevos, arroz, carne y pescado.",
            SpanishComplexListSemicolon,
            "Compré pan, leche y huevos; arroz, carne y pescado.",
        );
    }

    #[test]
    fn no_lint_for_simple_enumeration() {
        assert_lint_count(
            "Compré pan, leche y huevos.",
            SpanishComplexListSemicolon,
            0,
        );
    }

    #[test]
    fn no_lint_when_groups_already_separated() {
        assert_lint_count(
            "Compré pan, leche y huevos; arroz, carne y pescado.",
            SpanishComplexListSemicolon,
            0,
        );
    }

    #[test]
    fn no_lint_for_relative_clauses() {
        assert_lint_count(
            "Juan, que es alto y fuerte, y María, que es baja, vinieron.",
            SpanishComplexListSemicolon,
            0,
        );
    }

    #[test]
    fn suggests_angle_quotes_in_spain() {
        assert_suggestion_result(
            "Dijo \"hola\".",
            SpanishQuoteStyle::new(Dialect::Spain),
            "Dijo «hola».",
        );
    }

    #[test]
    fn suggests_smart_quotes_in_mexico() {
        assert_suggestion_result(
            "Dijo \"hola\".",
            SpanishQuoteStyle::new(Dialect::Mexico),
            "Dijo “hola”.",
        );
    }

    #[test]
    fn quote_style_ignores_smart_quotes() {
        assert_lint_count("Dijo “hola”.", SpanishQuoteStyle::new(Dialect::Spain), 0);
    }
}
