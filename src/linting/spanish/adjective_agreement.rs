use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::is_haber_form;
use crate::syntax::SentenceSyntax;
use crate::{Document, Gender, GrammaticalNumber, NonFiniteVerbForm, Token, TokenStringExt};

/// Checks gender/number agreement between a noun and a following adjective.
pub struct SpanishAdjectiveAgreement;

fn target_suffix(gender: Gender, number: GrammaticalNumber) -> &'static str {
    match (gender, number) {
        (Gender::Masculine, GrammaticalNumber::Singular) => "o",
        (Gender::Feminine, GrammaticalNumber::Singular) => "a",
        (Gender::Masculine, GrammaticalNumber::Plural) => "os",
        (Gender::Feminine, GrammaticalNumber::Plural) => "as",
    }
}

fn with_suffix(adjective: &[char], suffix: &str) -> Option<Vec<char>> {
    let text: String = adjective.iter().collect();

    let (stem, current_suffix) = text
        .strip_suffix("os")
        .map(|stem| (stem, "os"))
        .or_else(|| text.strip_suffix("as").map(|stem| (stem, "as")))
        .or_else(|| text.strip_suffix('o').map(|stem| (stem, "o")))
        .or_else(|| text.strip_suffix('a').map(|stem| (stem, "a")))?;

    if current_suffix == suffix {
        return None;
    }

    Some(format!("{stem}{suffix}").chars().collect())
}

/// Masculine singular adjectives that can be used adverbially with a verb:
/// `procesa las cosas distinto`, `habla claro`, `piensa diferente`.
static ADVERBIAL_ADJECTIVES: &[&str] = &[
    "alto",
    "bajo",
    "bonito",
    "claro",
    "correcto",
    "diferente",
    "difícil",
    "directo",
    "distinto",
    "duro",
    "estupendo",
    "exacto",
    "fácil",
    "feo",
    "fino",
    "fuerte",
    "igual",
    "justo",
    "lento",
    "limpio",
    "perfecto",
    "primero",
    "rápido",
    "raro",
    "rico",
    "seguro",
    "suave",
];

static AMBIGUOUS_GENDER_NOUNS: &[&str] = &[
    "app", "apps", "web", "webs", "demo", "demos", "review", "reviews", "sauna", "saunas",
    "selfie", "selfies",
];

fn same_agreement(left: &crate::DictWordMetadata, right: &crate::DictWordMetadata) -> bool {
    left.gender.is_some()
        && left.gender == right.gender
        && left.grammatical_number.is_some()
        && left.grammatical_number == right.grammatical_number
}

fn check_pair(
    noun: &Token,
    adjective: &Token,
    source: &[char],
    adjacent_noun: Option<&Token>,
) -> Option<Lint> {
    let noun_meta = noun.kind.as_word()?.as_ref()?;
    let adjective_meta = adjective.kind.as_word()?.as_ref()?;

    adjective_meta.adjective?;

    // `Cada quien procesa las cosas distinto`: the masculine singular form is
    // an adverb of manner (“de manera distinta”), not a modifier of `cosas`.
    // The same applies to adverb/adjective homographs such as `solo` in
    // `es solo cuestión`.
    if adjective_meta.gender == Some(Gender::Masculine)
        && adjective_meta.grammatical_number == Some(GrammaticalNumber::Singular)
        && (adjective_meta.adverb.is_some()
            || super::agreement::word_in(adjective, source, ADVERBIAL_ADJECTIVES))
    {
        return None;
    }

    if adjective
        .get_ch(source)
        .first()
        .is_some_and(|first| first.is_uppercase())
        || noun_meta.adverb.is_some()
    {
        return None;
    }

    // A participle can act as an adjective, and a noun can have an adjective
    // homograph. Both are too ambiguous for a reliable agreement suggestion.
    if noun_meta.adjective.is_some()
        || super::agreement::word_in(noun, source, AMBIGUOUS_GENDER_NOUNS)
    {
        return None;
    }

    // An adjective that agrees with the noun on its other side belongs to that
    // noun phrase, not to this one: `la campaña Pequeños cambios`.
    if let Some(other) = adjacent_noun {
        let low = adjective.span.start.min(other.span.start);
        let high = adjective.span.end.max(other.span.end);
        if source
            .get(low..high)
            .is_some_and(|slice| slice.contains(&'-'))
        {
            return None;
        }
        if let Some(other_meta) = other.kind.as_word().and_then(|word| word.as_ref())
            && other_meta.noun.is_some()
            && same_agreement(other_meta, adjective_meta)
        {
            return None;
        }
    }

    if adjective.get_ch(source).contains(&'-') {
        return None;
    }

    let past_participle = |meta: &crate::DictWordMetadata| {
        meta.verb
            .and_then(|verb| verb.spanish)
            .and_then(|spanish| spanish.non_finite)
            == Some(NonFiniteVerbForm::PastParticiple)
    };
    if past_participle(noun_meta)
        || past_participle(adjective_meta)
        || (noun_meta.adjective.is_some() && adjective_meta.noun.is_some())
    {
        return None;
    }

    let inferred = super::agreement::infer_gender_number(noun.get_ch(source));
    if noun_meta.noun.is_none() && inferred.is_none() {
        return None;
    }

    let (noun_gender, noun_number) = noun_meta
        .gender
        .zip(noun_meta.grammatical_number)
        .or(inferred)?;
    let (Some(adj_gender), Some(adj_number)) =
        (adjective_meta.gender, adjective_meta.grammatical_number)
    else {
        return None;
    };

    if noun_gender == adj_gender && noun_number == adj_number {
        return None;
    }

    let adjective_text = adjective.get_ch(source);
    let replacement = with_suffix(adjective_text, target_suffix(noun_gender, noun_number))?;

    Some(Lint {
        span: adjective.span,
        lint_kind: LintKind::Agreement,
        suggestions: vec![Suggestion::replace_with_match_case(
            replacement,
            adjective_text,
        )],
        message: "El adjetivo debe concordar en género y número con el sustantivo.".to_owned(),
        ..Default::default()
    })
}

impl Linter for SpanishAdjectiveAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for chunk in document.iter_chunks() {
            let words: Vec<Token> = chunk.iter_words().cloned().collect();
            let word_refs: Vec<&Token> = words.iter().collect();
            let syntax = SentenceSyntax::new(&word_refs, source);

            for index in 0..words.len().saturating_sub(1) {
                let left = &words[index];
                let right = &words[index + 1];
                let previous = index
                    .checked_sub(1)
                    .and_then(|previous| words.get(previous));

                // `He escrito cartas`: the participle belongs to a compound
                // tense and does not agree with the object.
                let compound_participle = previous.is_some_and(|previous| {
                    is_haber_form(previous, source)
                        && ((left.kind.as_word().is_some()
                            && super::agreement::metadata(left)
                                .and_then(|meta| meta.verb)
                                .and_then(|verb| verb.spanish)
                                .is_some_and(|spanish| spanish.non_finite.is_some()))
                            || (right.kind.as_word().is_some()
                                && super::agreement::metadata(right)
                                    .and_then(|meta| meta.verb)
                                    .and_then(|verb| verb.spanish)
                                    .is_some_and(|spanish| spanish.non_finite.is_some())))
                });
                if compound_participle {
                    continue;
                }

                let next = words.get(index + 2);
                let before = index.checked_sub(1).and_then(|i| words.get(i));
                let conjunction = |word: &&Token| {
                    super::agreement::word_in(word, source, &["y", "e", "o", "u", "ni"])
                };
                let coordinated_left = before.is_some_and(|word| {
                    conjunction(&word)
                        || (super::agreement::is_adjective(left)
                            && super::agreement::is_adjective(word))
                });
                let coordinated_right = next.is_some_and(|word| {
                    conjunction(&word)
                        || (super::agreement::is_adjective(right)
                            && super::agreement::is_adjective(word))
                });
                let right_target = syntax.modifier_target(index + 1);
                let left_target = syntax.modifier_target(index);
                if !coordinated_left
                    && right_target.is_none_or(|target| target == index)
                    && let Some(lint) = check_pair(left, right, source, next)
                {
                    lints.push(lint);
                }
                if !coordinated_right
                    && left_target.is_none_or(|target| target == index + 1)
                    && let Some(lint) = check_pair(right, left, source, before)
                {
                    lints.push(lint);
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda el adjetivo con el género y número del sustantivo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAdjectiveAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_casa_blanco() {
        assert_suggestion_result(
            "La casa blanco es grande.",
            SpanishAdjectiveAgreement,
            "La casa blanca es grande.",
        );
    }

    #[test]
    fn corrects_casa_blancos() {
        assert_suggestion_result(
            "La casa blancos es grande.",
            SpanishAdjectiveAgreement,
            "La casa blanca es grande.",
        );
    }

    #[test]
    fn corrects_casas_blanco() {
        assert_suggestion_result(
            "Las casas blanco son grandes.",
            SpanishAdjectiveAgreement,
            "Las casas blancas son grandes.",
        );
    }

    #[test]
    fn corrects_libro_blanca() {
        assert_suggestion_result(
            "El libro blanca es bueno.",
            SpanishAdjectiveAgreement,
            "El libro blanco es bueno.",
        );
    }

    #[test]
    fn corrects_libros_blancas() {
        assert_suggestion_result(
            "Los libros blancas son buenos.",
            SpanishAdjectiveAgreement,
            "Los libros blancos son buenos.",
        );
    }

    #[test]
    fn corrects_coche_nueva() {
        assert_suggestion_result(
            "El coche nueva es rápido.",
            SpanishAdjectiveAgreement,
            "El coche nuevo es rápido.",
        );
    }

    #[test]
    fn corrects_coches_nueva() {
        assert_suggestion_result(
            "Los coches nueva son rápidos.",
            SpanishAdjectiveAgreement,
            "Los coches nuevos son rápidos.",
        );
    }

    #[test]
    fn corrects_mesa_pequeno() {
        assert_suggestion_result(
            "La mesa pequeño es bonita.",
            SpanishAdjectiveAgreement,
            "La mesa pequeña es bonita.",
        );
    }

    #[test]
    fn corrects_mesas_pequeno() {
        assert_suggestion_result(
            "Las mesas pequeño son bonitas.",
            SpanishAdjectiveAgreement,
            "Las mesas pequeñas son bonitas.",
        );
    }

    #[test]
    fn corrects_problema_nueva() {
        assert_suggestion_result(
            "El problema nueva es grave.",
            SpanishAdjectiveAgreement,
            "El problema nuevo es grave.",
        );
    }

    #[test]
    fn no_lint_for_casa_blanca() {
        assert_lint_count("La casa blanca es grande.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_libro_nuevo() {
        assert_lint_count("El libro nuevo es bueno.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_casas_blancas() {
        assert_lint_count(
            "Las casas blancas son grandes.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_mano_pequena() {
        assert_lint_count("La mano pequeña es bonita.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adjective_before_noun() {
        assert_lint_count("La blanca casa es grande.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn corrects_prenominal_blanco() {
        assert_suggestion_result(
            "La blanco casa es grande.",
            SpanishAdjectiveAgreement,
            "La blanca casa es grande.",
        );
    }

    #[test]
    fn corrects_prenominal_pequeno() {
        assert_suggestion_result(
            "La pequeño mesa es bonita.",
            SpanishAdjectiveAgreement,
            "La pequeña mesa es bonita.",
        );
    }

    #[test]
    fn corrects_prenominal_nueva() {
        assert_suggestion_result(
            "Los nueva libros son buenos.",
            SpanishAdjectiveAgreement,
            "Los nuevos libros son buenos.",
        );
    }

    #[test]
    fn no_lint_for_unknown_adjective() {
        assert_lint_count(
            "La casa interesante es grande.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn corrects_suffix_gender_crisis() {
        assert_suggestion_result(
            "La crisis económico es grave.",
            SpanishAdjectiveAgreement,
            "La crisis económica es grave.",
        );
    }

    #[test]
    fn corrects_suffix_gender_analisis() {
        assert_suggestion_result(
            "El análisis detallada es útil.",
            SpanishAdjectiveAgreement,
            "El análisis detallado es útil.",
        );
    }

    #[test]
    fn corrects_suffix_gender_hipnosis() {
        assert_suggestion_result(
            "La hipnosis profundo funciona.",
            SpanishAdjectiveAgreement,
            "La hipnosis profunda funciona.",
        );
    }

    #[test]
    fn corrects_elliptical_subject_predicate() {
        assert_suggestion_result(
            "Las casas son grandes y los pisos pequeño.",
            SpanishAdjectiveAgreement,
            "Las casas son grandes y los pisos pequeños.",
        );
    }

    #[test]
    fn no_lint_for_haber_compound() {
        assert_lint_count("He escrito cartas.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_unknown_noun() {
        assert_lint_count("El xyz nuevo es bueno.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_passive_participle() {
        assert_lint_count(
            "Las casas pueden ser pintadas blancas.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_noun_noun_pair() {
        assert_lint_count(
            "Los formularios web guardan información.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adjective_agreeing_with_following_noun() {
        assert_lint_count(
            "La campaña pequeños cambios funciona.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_hyphenated_adjective() {
        assert_lint_count(
            "La jurisprudencia contencioso-administrativa es amplia.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_coordinated_nouns_and_adjective() {
        assert_lint_count(
            "La lengua y cultura españolas son importantes.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_ambiguous_app_gender() {
        assert_lint_count("La nueva app funciona.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adverbial_distinto() {
        assert_lint_count(
            "Cada quien procesa las cosas distinto.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_diferente() {
        assert_lint_count(
            "Cada quien procesa las cosas diferente.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_igual() {
        assert_lint_count("Los niños piensan igual.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adverbial_claro() {
        assert_lint_count(
            "La profesora explica las lecciones claro.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_alto() {
        assert_lint_count("Los estudiantes hablan alto.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adverbial_bajo() {
        assert_lint_count("Los estudiantes hablan bajo.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adverbial_rapido() {
        assert_lint_count(
            "Los corredores cruzan la meta rápido.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_lento() {
        assert_lint_count(
            "Los ciclistas suben la cuesta lento.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_duro() {
        assert_lint_count(
            "Los atletas entrenan la resistencia duro.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_fuerte() {
        assert_lint_count(
            "Los vecinos reclaman la decisión fuerte.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_perfecto() {
        assert_lint_count(
            "El equipo resuelve los problemas perfecto.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_raro() {
        assert_lint_count(
            "Las personas actúan las crisis raro.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_bonito() {
        assert_lint_count(
            "La cantante interpreta las canciones bonito.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_rico() {
        assert_lint_count(
            "La abuela prepara las comidas rico.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_directo() {
        assert_lint_count(
            "El gerente plantea las propuestas directo.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_adverbial_justo() {
        assert_lint_count(
            "Los bomberos apagan los incendios justo.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_agreement_with_distintas() {
        assert_lint_count(
            "Cada quien procesa las cosas distintas.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_distintamente() {
        assert_lint_count(
            "Cada quien procesa las cosas distintamente.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_phrase_de_manera_distinta() {
        assert_lint_count(
            "Cada quien procesa las cosas de manera distinta.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn corrects_feminine_plural_mismatch_with_distintos() {
        assert_suggestion_result(
            "Cada quien procesa las cosas distintos.",
            SpanishAdjectiveAgreement,
            "Cada quien procesa las cosas distintas.",
        );
    }

    #[test]
    fn no_lint_for_adverbial_solo_before_noun() {
        assert_lint_count(
            "Es solo cuestión de leer un poco de documentación.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn corrects_non_adverbial_masculine_plural() {
        assert_suggestion_result(
            "Las casas nuevos son grandes.",
            SpanishAdjectiveAgreement,
            "Las casas nuevas son grandes.",
        );
    }
}
