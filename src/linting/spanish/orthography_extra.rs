use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Punctuation, Span, Token, TokenKind, TokenStringExt};

static ABBREVIATIONS: &[&str] = &[
    "sr", "sra", "srta", "dr", "dra", "ud", "uds", "etc", "pág", "págs", "núm", "núms",
];

static UNITS: &[&str] = &[
    "kg", "km", "cm", "mm", "m", "g", "mg", "l", "ml", "h", "min", "s", "km/h", "m/s",
];

static PREFIXES: &[&str] = &[
    "anti", "auto", "co", "contra", "des", "entre", "extra", "hiper", "infra", "inter", "intra",
    "macro", "micro", "mini", "multi", "neo", "poli", "post", "pre", "pro", "re", "semi", "sobre",
    "sub", "super", "trans", "ultra", "vice",
];

/// Adds the period to common abbreviations: `Sr` → `Sr.`, `etc` → `etc.`.
pub struct SpanishAbbreviation;

impl Linter for SpanishAbbreviation {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            if !ABBREVIATIONS.iter().any(|abbr| text.eq_str(abbr)) {
                continue;
            }
            if source.get(word.span.end) == Some(&'.') {
                continue;
            }
            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::InsertAfter(vec!['.'])],
                message: "La abreviatura se escribe con punto.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Añade el punto en abreviaturas como `Sr.`, `Ud.` o `etc.`."
    }
}

/// Inserts a space between a number and its unit: `5kg` → `5 kg`.
pub struct SpanishUnitSpacing;

impl Linter for SpanishUnitSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();
        let tokens: Vec<&Token> = document.tokens().collect();

        for pair in tokens.windows(2) {
            let number = pair[0];
            let unit = pair[1];
            if !matches!(number.kind, TokenKind::Number(_)) || number.span.end != unit.span.start {
                continue;
            }
            let is_unit = match unit.kind {
                TokenKind::Punctuation(Punctuation::Currency(_)) => true,
                _ => unit.get_ch(source).eq_any_ignore_ascii_case_str(UNITS),
            };
            if !is_unit {
                continue;
            }
            lints.push(Lint {
                span: number.span,
                lint_kind: LintKind::Formatting,
                suggestions: vec![Suggestion::InsertAfter(vec![' '])],
                message: "Se deja un espacio entre la cifra y la unidad.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Separa las cifras de sus unidades: `5kg` → `5 kg`."
    }
}

/// Removes a hyphen after a productive prefix when the second element is a
/// lowercase word: `anti-virus` → `antivirus`.
pub struct SpanishPrefixHyphen;

impl Linter for SpanishPrefixHyphen {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();
        let tokens: Vec<&Token> = document.tokens().collect();

        for triple in tokens.windows(3) {
            let prefix = triple[0];
            let hyphen = triple[1];
            let rest = triple[2];
            if !prefix.get_ch(source).eq_any_ignore_ascii_case_str(PREFIXES)
                || !matches!(hyphen.kind, TokenKind::Punctuation(Punctuation::Hyphen))
            {
                continue;
            }
            let rest_text = rest.get_ch(source);
            let Some(first) = rest_text.first() else {
                continue;
            };
            if !first.is_lowercase() {
                continue;
            }
            lints.push(Lint {
                span: hyphen.span,
                lint_kind: LintKind::Formatting,
                suggestions: vec![Suggestion::Remove],
                message: "Los prefijos se escriben unidos cuando el segundo elemento es una palabra simple."
                    .to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Elimina guiones innecesarios tras prefijos: `anti-virus` → `antivirus`."
    }
}

/// Adds a space after the internal periods of compound abbreviations and
/// normalizes the numero sign: `EE.UU.` → `EE. UU.`, `nº` → `n.º`.
pub struct SpanishAbbreviationSpacing;

static ABBREVIATION_FIXES: &[(&str, &str)] = &[
    ("EE.UU.", "EE. UU."),
    ("EE.UU", "EE. UU."),
    ("ee.uu.", "ee. uu."),
    ("a.C.", "a. C."),
    ("d.C.", "d. C."),
    ("a.C", "a. C."),
    ("d.C", "d. C."),
    ("nº", "n.º"),
    ("n°", "n.º"),
    ("Nº", "N.º"),
    ("N°", "N.º"),
];

fn find_all(source: &[char], needle: &str) -> Vec<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || source.len() < needle.len() {
        return Vec::new();
    }
    source
        .windows(needle.len())
        .enumerate()
        .filter_map(|(index, window)| (window == needle.as_slice()).then_some(index))
        .collect()
}

impl Linter for SpanishAbbreviationSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for (wrong, right) in ABBREVIATION_FIXES {
            for start in find_all(source, wrong) {
                let end = start + wrong.chars().count();
                // The shorter variant is only for input that lacks the final
                // period; when it is present the longer pattern owns the fix.
                if matches!(*wrong, "EE.UU" | "a.C" | "d.C") && source.get(end) == Some(&'.') {
                    continue;
                }
                lints.push(Lint {
                    span: Span::new(start, end),
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        right.chars().collect(),
                        &source[start..end],
                    )],
                    message: "La abreviatura compuesta se escribe con espacio y punto.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige abreviaturas compuestas: `EE.UU.` → `EE. UU.`, `nº` → `n.º`."
    }
}

#[cfg(test)]
mod tests {
    use super::{
        SpanishAbbreviation, SpanishAbbreviationSpacing, SpanishPrefixHyphen, SpanishUnitSpacing,
    };
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_sr() {
        assert_suggestion_result(
            "El Sr García llegó.",
            SpanishAbbreviation,
            "El Sr. García llegó.",
        );
    }

    #[test]
    fn corrects_ud() {
        assert_suggestion_result("Ud venga mañana.", SpanishAbbreviation, "Ud. venga mañana.");
    }

    #[test]
    fn corrects_etc() {
        assert_suggestion_result("Pan, leche, etc", SpanishAbbreviation, "Pan, leche, etc.");
    }

    #[test]
    fn no_lint_for_abbreviation_with_period() {
        assert_lint_count("El Sr. García llegó.", SpanishAbbreviation, 0);
    }

    #[test]
    fn corrects_unit_spacing() {
        assert_suggestion_result("Pesa 5kg.", SpanishUnitSpacing, "Pesa 5 kg.");
    }

    #[test]
    fn no_lint_for_percent_without_space() {
        assert_lint_count("Sube un 20%.", SpanishUnitSpacing, 0);
    }

    #[test]
    fn no_lint_for_hundred_percent() {
        assert_lint_count("Están hechos al 100% con la sal.", SpanishUnitSpacing, 0);
    }

    #[test]
    fn no_lint_for_spaced_unit() {
        assert_lint_count("Pesa 5 kg.", SpanishUnitSpacing, 0);
    }

    #[test]
    fn corrects_prefix_hyphen() {
        assert_suggestion_result("Es anti-virus.", SpanishPrefixHyphen, "Es antivirus.");
    }

    #[test]
    fn corrects_re_hacer() {
        assert_suggestion_result("Voy a re-hacerlo.", SpanishPrefixHyphen, "Voy a rehacerlo.");
    }

    #[test]
    fn no_lint_for_acronym_after_prefix() {
        assert_lint_count("Es pro-UE.", SpanishPrefixHyphen, 0);
    }

    #[test]
    fn corrects_ee_uu() {
        assert_suggestion_result(
            "Vive en EE.UU.",
            SpanishAbbreviationSpacing,
            "Vive en EE. UU.",
        );
    }

    #[test]
    fn corrects_numero_sign() {
        assert_suggestion_result("El nº 5.", SpanishAbbreviationSpacing, "El n.º 5.");
    }

    #[test]
    fn corrects_before_christ() {
        assert_suggestion_result(
            "En el año 100 a.C.",
            SpanishAbbreviationSpacing,
            "En el año 100 a. C.",
        );
    }

    #[test]
    fn no_lint_for_spaced_ee_uu() {
        assert_lint_count("Vive en EE. UU.", SpanishAbbreviationSpacing, 0);
    }
}
