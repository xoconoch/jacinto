use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{CharStringExt, Dialect, Document, Token, TokenStringExt};

static VOSEO_TO_TU: &[(&str, &str)] = &[
    ("tenés", "tienes"),
    ("sos", "eres"),
    ("podés", "puedes"),
    ("querés", "quieres"),
    ("sabés", "sabes"),
    ("venís", "vienes"),
    ("decís", "dices"),
    ("hacés", "haces"),
    ("ponés", "pones"),
    ("salís", "sales"),
    ("vivís", "vives"),
    ("comés", "comes"),
    ("hablás", "hablas"),
    ("estudiás", "estudias"),
    ("trabajás", "trabajas"),
    ("pensás", "piensas"),
    ("sentís", "sientes"),
    ("dormís", "duermes"),
    ("pedís", "pides"),
    ("jugás", "juegas"),
    ("pagás", "pagas"),
];

static PERCEPTION_VERBS: &[&str] = &[
    "vi",
    "viste",
    "vio",
    "vimos",
    "visteis",
    "vieron",
    "conocí",
    "conociste",
    "conoció",
    "conocimos",
    "conocisteis",
    "conocieron",
    "miré",
    "miraste",
    "miró",
    "miramos",
    "miraron",
    "escuché",
    "escuchaste",
    "escuchó",
    "escuchamos",
    "escucharon",
];

static SPEECH_VERBS: &[&str] = &[
    "dije",
    "dijiste",
    "dijo",
    "dijimos",
    "dijisteis",
    "dijeron",
    "conté",
    "contaste",
    "contó",
    "contamos",
    "contaron",
    "pregunté",
    "preguntaste",
    "preguntó",
    "preguntamos",
    "preguntaron",
    "respondí",
    "respondiste",
    "respondió",
    "respondimos",
    "respondieron",
    "expliqué",
    "explicó",
    "explicaron",
    "comuniqué",
    "comunicó",
    "comunicaron",
    "avisé",
    "avisó",
    "avisaron",
];

/// Flags voseo in dialects where `tú` is the standard informal pronoun.
pub struct SpanishVoseo {
    dialect: Dialect,
}

impl SpanishVoseo {
    pub fn new(dialect: Dialect) -> Self {
        Self { dialect }
    }
}

impl Linter for SpanishVoseo {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        if self.dialect != Dialect::Spain {
            return Vec::new();
        }
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            for index in 0..words.len().saturating_sub(1) {
                if !word_is(words[index], source, "vos") {
                    continue;
                }
                let verb = words[index + 1];
                let verb_text = verb.get_ch(source).to_lower();
                let Some((_, tuteo)) = VOSEO_TO_TU
                    .iter()
                    .find(|(voseo, _)| verb_text.as_ref().eq_str(voseo))
                else {
                    continue;
                };

                let span = crate::Span::new(words[index].span.start, verb.span.end);
                let replacement = format!("tú {tuteo}");
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Regionalism,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        &source[span.start..span.end],
                    )],
                    message: "En esta variante se usa `tú` en lugar de `vos`.".to_owned(),
                    ..Default::default()
                });
            }
        }
        lints
    }

    fn description(&self) -> &'static str {
        "Normaliza el voseo a `tú` en variantes que no lo usan."
    }
}

/// Flags leísmo outside Spain: `le vi` → `lo vi`.
pub struct SpanishLeismo {
    dialect: Dialect,
}

impl SpanishLeismo {
    pub fn new(dialect: Dialect) -> Self {
        Self { dialect }
    }
}

impl Linter for SpanishLeismo {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        if self.dialect == Dialect::Spain {
            return Vec::new();
        }
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            for index in 0..words.len().saturating_sub(1) {
                if !word_is(words[index], source, "le") {
                    continue;
                }
                if !word_in(words[index + 1], source, PERCEPTION_VERBS) {
                    continue;
                }
                lints.push(Lint {
                    span: words[index].span,
                    lint_kind: LintKind::Regionalism,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "lo".chars().collect(),
                        words[index].get_ch(source),
                    )],
                    message: "En esta variante se usa `lo/la` para el objeto directo.".to_owned(),
                    ..Default::default()
                });
            }
        }
        lints
    }

    fn description(&self) -> &'static str {
        "Señala leísmo en variantes que prefieren `lo/la` para el objeto directo."
    }
}

/// Flags laísmo and loísmo, nonstandard in all Spanish variants.
pub struct SpanishLaismoLoismo;

impl Linter for SpanishLaismoLoismo {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            for index in 0..words.len().saturating_sub(2) {
                let pronoun = words[index];
                let verb = words[index + 1];
                let pronoun_text = pronoun.get_ch(source).to_lower();

                // Laísmo: la/las + verbo de habla + que.
                if matches!(pronoun_text.as_ref().to_string().as_str(), "la" | "las")
                    && word_in(verb, source, SPEECH_VERBS)
                    && word_is(words[index + 2], source, "que")
                {
                    let replacement = if pronoun_text.as_ref().eq_str("la") {
                        "le"
                    } else {
                        "les"
                    };
                    lints.push(Lint {
                        span: pronoun.span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            pronoun.get_ch(source),
                        )],
                        message: "El objeto indirecto se escribe `le/les`, no `la/las` (laísmo)."
                            .to_owned(),
                        ..Default::default()
                    });
                }

                // Loísmo: lo/los + verbo de habla + a + persona.
                if matches!(pronoun_text.as_ref().to_string().as_str(), "lo" | "los")
                    && word_in(verb, source, SPEECH_VERBS)
                    && word_is(words[index + 2], source, "a")
                    && words.get(index + 3).is_some_and(|next| {
                        next.kind.is_proper_noun()
                            || word_in(
                                next,
                                source,
                                &["él", "ella", "ellos", "ellas", "usted", "ustedes"],
                            )
                    })
                {
                    let replacement = if pronoun_text.as_ref().eq_str("lo") {
                        "le"
                    } else {
                        "les"
                    };
                    lints.push(Lint {
                        span: pronoun.span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            pronoun.get_ch(source),
                        )],
                        message: "El objeto indirecto se escribe `le/les`, no `lo/los` (loísmo)."
                            .to_owned(),
                        ..Default::default()
                    });
                }
            }
        }
        lints
    }

    fn description(&self) -> &'static str {
        "Señala laísmo y loísmo."
    }
}

#[cfg(test)]
mod tests {
    use super::{SpanishLaismoLoismo, SpanishLeismo, SpanishVoseo};
    use crate::Dialect;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn voseo_flagged_in_spain() {
        assert_suggestion_result(
            "Vos tenés razón.",
            SpanishVoseo::new(Dialect::Spain),
            "Tú tienes razón.",
        );
    }

    #[test]
    fn voseo_accepted_in_argentina() {
        assert_lint_count("Vos tenés razón.", SpanishVoseo::new(Dialect::Argentina), 0);
    }

    #[test]
    fn voseo_accepted_in_mexico() {
        assert_lint_count("Vos tenés razón.", SpanishVoseo::new(Dialect::Mexico), 0);
    }

    #[test]
    fn leismo_flagged_outside_spain() {
        assert_suggestion_result(
            "Le vi ayer.",
            SpanishLeismo::new(Dialect::Mexico),
            "Lo vi ayer.",
        );
    }

    #[test]
    fn leismo_accepted_in_spain() {
        assert_lint_count("Le vi ayer.", SpanishLeismo::new(Dialect::Spain), 0);
    }

    #[test]
    fn corrects_laismo() {
        assert_suggestion_result(
            "La dije que viniera.",
            SpanishLaismoLoismo,
            "Le dije que viniera.",
        );
    }

    #[test]
    fn corrects_loismo() {
        assert_suggestion_result("Lo dije a Juan.", SpanishLaismoLoismo, "Le dije a Juan.");
    }

    #[test]
    fn no_lint_for_direct_object() {
        assert_lint_count("La vi ayer.", SpanishLaismoLoismo, 0);
    }

    #[test]
    fn no_lint_for_lo_dije_ayer() {
        assert_lint_count("Lo dije ayer.", SpanishLaismoLoismo, 0);
    }
}
