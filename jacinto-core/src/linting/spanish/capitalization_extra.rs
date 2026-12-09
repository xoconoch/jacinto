use std::sync::LazyLock;

use hashbrown::HashSet;

use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Base demonyms in masculine singular form. Feminine and plural forms are
/// generated from these.
static DEMONYM_BASES: &[&str] = &[
    "español",
    "francés",
    "alemán",
    "italiano",
    "portugués",
    "inglés",
    "irlandés",
    "escocés",
    "galés",
    "holandés",
    "belga",
    "suizo",
    "austriaco",
    "húngaro",
    "polaco",
    "ruso",
    "ucraniano",
    "turco",
    "griego",
    "egipcio",
    "marroquí",
    "argelino",
    "nigeriano",
    "sudafricano",
    "brasileño",
    "argentino",
    "uruguayo",
    "paraguayo",
    "chileno",
    "peruano",
    "boliviano",
    "ecuatoriano",
    "colombiano",
    "venezolano",
    "mexicano",
    "cubano",
    "dominicano",
    "puertorriqueño",
    "guatemalteco",
    "hondureño",
    "salvadoreño",
    "nicaragüense",
    "costarricense",
    "panameño",
    "estadounidense",
    "canadiense",
    "australiano",
    "neozelandés",
    "chino",
    "japonés",
    "coreano",
    "indio",
    "pakistaní",
    "vietnamita",
    "tailandés",
    "filipino",
    "indonesio",
    "malasio",
    "madrileño",
    "sevillano",
    "valenciano",
    "bilbaíno",
    "granadino",
    "barcelonés",
    "catalán",
    "gallego",
    "andaluz",
    "aragonés",
    "asturiano",
    "canario",
    "extremeño",
    "riojano",
    "navarro",
    "vasco",
    "castellano",
    "manchego",
    "murciano",
    "salmantino",
    "toledano",
    "cordobés",
    "malagueño",
    "gaditano",
    "alavés",
    "guipuzcoano",
    "vizcaíno",
];

static SEASONS: &[&str] = &["primavera", "verano", "otoño", "invierno"];

static TITLES: &[&str] = &[
    "presidente",
    "presidenta",
    "rey",
    "reina",
    "papa",
    "director",
    "directora",
    "ministro",
    "ministra",
    "doctor",
    "doctora",
    "profesor",
    "profesora",
    "gobernador",
    "gobernadora",
    "alcalde",
    "alcaldesa",
    "senador",
    "senadora",
    "diputado",
    "diputada",
    "embajador",
    "embajadora",
    "general",
    "coronel",
    "capitán",
    "comandante",
    "obispo",
    "cardenal",
    "don",
    "doña",
    "señor",
    "señora",
    "señorita",
    "licenciado",
    "licenciada",
    "ingeniero",
    "ingeniera",
    "arquitecto",
    "arquitecta",
];

static ACRONYMS: &[(&str, &str)] = &[
    ("ovni", "ovni"),
    ("sida", "sida"),
    ("laser", "láser"),
    ("radar", "radar"),
    ("pyme", "pyme"),
    ("tic", "tic"),
];

static DEMONYMS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let mut forms = HashSet::new();
    for base in DEMONYM_BASES {
        add_variants(&mut forms, base);
    }
    forms
});

fn add_variants(forms: &mut HashSet<String>, base: &str) {
    forms.insert(base.to_owned());

    if let Some(stem) = base.strip_suffix('o') {
        let feminine = format!("{stem}a");
        forms.insert(format!("{base}s"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if let Some(stem) = base.strip_suffix('z') {
        let plural_stem = format!("{stem}c");
        let feminine = format!("{plural_stem}a");
        forms.insert(format!("{plural_stem}es"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if let Some(stem) = base.strip_suffix("és") {
        let plain = format!("{stem}es");
        let feminine = format!("{plain}a");
        forms.insert(format!("{plain}es"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if let Some(stem) = base.strip_suffix("án") {
        let plain = format!("{stem}an");
        let feminine = format!("{plain}a");
        forms.insert(format!("{plain}es"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if let Some(stem) = base.strip_suffix("ín") {
        let plain = format!("{stem}in");
        let feminine = format!("{plain}a");
        forms.insert(format!("{plain}es"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if let Some(stem) = base.strip_suffix("ón") {
        let plain = format!("{stem}on");
        let feminine = format!("{plain}a");
        forms.insert(format!("{plain}es"));
        forms.insert(format!("{feminine}s"));
        forms.insert(feminine);
    } else if base.ends_with('í') || base.ends_with('ú') {
        forms.insert(format!("{base}s"));
        forms.insert(format!("{base}es"));
    } else if base.ends_with(|c: char| c.is_ascii_alphabetic() && !"aeiou".contains(c)) {
        forms.insert(format!("{base}a"));
        forms.insert(format!("{base}es"));
        forms.insert(format!("{base}as"));
    } else {
        forms.insert(format!("{base}s"));
    }
}

fn lowercase_mid_sentence(
    document: &Document,
    is_candidate: impl Fn(
        &str,
        Option<&crate::Token>,
        Option<&crate::Token>,
        Option<crate::names::NameSpan>,
    ) -> bool,
    message: &str,
) -> Vec<Lint> {
    let mut lints = Vec::new();
    let source = document.get_source();

    for sentence in document.iter_sentences() {
        let words: Vec<&crate::Token> = sentence.iter_words().collect();
        let name_spans = crate::names::word_name_spans(&words, source);
        for (index, word) in words.iter().enumerate().skip(1) {
            let text = word.get_ch(source);
            let lower = text.to_lower();
            let lower_text: String = lower.iter().collect();
            let previous = index.checked_sub(1).and_then(|i| words.get(i)).copied();
            let next = words.get(index + 1).copied();
            let name = crate::names::in_name_span(&name_spans, index);
            if !is_candidate(&lower_text, previous, next, name) {
                continue;
            }
            let Some(first) = text.first() else {
                continue;
            };
            if !first.is_uppercase() || text.iter().all(|c| c.is_uppercase()) {
                continue;
            }
            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Capitalization,
                suggestions: vec![Suggestion::ReplaceWith(
                    text.iter().flat_map(|c| c.to_lowercase()).collect(),
                )],
                message: message.to_owned(),
                ..Default::default()
            });
        }
    }

    lints
}

/// Lowercases demonyms in the middle of a sentence.
pub struct SpanishDemonymCase;

impl Linter for SpanishDemonymCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        lowercase_mid_sentence(
            document,
            |word, previous, _next, name| {
                if let Some(span) = name {
                    if span.len() > 1 {
                        return false;
                    }
                    let previous_allows = previous
                        .is_some_and(|token| token.kind.is_verb() || token.kind.is_determiner());
                    if !previous_allows {
                        return false;
                    }
                }
                DEMONYMS.contains(word)
            },
            "Los gentilicios se escriben con minúscula.",
        )
    }

    fn description(&self) -> &'static str {
        "Escribe los gentilicios en minúscula."
    }
}

/// Lowercases seasons in the middle of a sentence.
pub struct SpanishSeasonCase;

impl Linter for SpanishSeasonCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        lowercase_mid_sentence(
            document,
            |word, _, _, _| SEASONS.contains(&word),
            "Las estaciones se escriben con minúscula.",
        )
    }

    fn description(&self) -> &'static str {
        "Escribe las estaciones en minúscula."
    }
}

/// Lowercases common titles used as common nouns.
pub struct SpanishTitleCase;

impl Linter for SpanishTitleCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        lowercase_mid_sentence(
            document,
            |word, _previous, next, name| {
                if let Some(span) = name {
                    if span.len() > 1 {
                        let next_is_title = next.is_some_and(|token| {
                            let text: String = token.get_ch(source).iter().collect();
                            TITLES.contains(&text.to_lowercase().as_str())
                        });
                        let honorific =
                            matches!(word, "señor" | "señora" | "señorita" | "don" | "doña");
                        if !honorific || next_is_title {
                            return false;
                        }
                    } else if !TITLES.contains(&word) {
                        return false;
                    }
                }
                TITLES.contains(&word)
            },
            "Los títulos se escriben con minúscula cuando son nombres comunes.",
        )
    }

    fn description(&self) -> &'static str {
        "Escribe los títulos y cargos en minúscula."
    }
}

/// Lowercases lexicalized acronyms that have become common nouns.
pub struct SpanishAcronymCase;

impl Linter for SpanishAcronymCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let lower = text.to_lower();
            let Some((_, replacement)) = ACRONYMS
                .iter()
                .find(|(acronym, _)| lower.as_ref().eq_str(acronym))
            else {
                continue;
            };
            if !text.iter().all(|c| c.is_uppercase()) {
                continue;
            }
            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Capitalization,
                suggestions: vec![Suggestion::ReplaceWith(replacement.chars().collect())],
                message: "Este acrónimo lexicalizado se escribe en minúscula.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Escribe en minúscula acrónimos lexicalizados como `ovni` o `sida`."
    }
}

#[cfg(test)]
mod tests {
    use super::{SpanishAcronymCase, SpanishDemonymCase, SpanishSeasonCase, SpanishTitleCase};
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn lowercases_madrileno() {
        assert_suggestion_result(
            "El médico es Madrileño.",
            SpanishDemonymCase,
            "El médico es madrileño.",
        );
    }

    #[test]
    fn lowercases_espanol_mid_sentence() {
        assert_suggestion_result(
            "Soy Español de nacimiento.",
            SpanishDemonymCase,
            "Soy español de nacimiento.",
        );
    }

    #[test]
    fn lowercases_plural_demonym() {
        assert_suggestion_result(
            "Los Franceses llegaron.",
            SpanishDemonymCase,
            "Los franceses llegaron.",
        );
    }

    #[test]
    fn no_lint_for_demonym_start() {
        assert_lint_count("Español es un idioma.", SpanishDemonymCase, 0);
    }

    #[test]
    fn no_lint_for_country_named_like_demonym() {
        assert_lint_count("Vivió en Filipinas y en Argentina.", SpanishDemonymCase, 0);
    }

    #[test]
    fn no_lint_for_institution_name() {
        assert_lint_count(
            "La Real Academia Española publicó el diccionario.",
            SpanishDemonymCase,
            0,
        );
    }

    #[test]
    fn no_lint_for_dominican_republic() {
        assert_lint_count("Viajó a la República Dominicana.", SpanishDemonymCase, 0);
    }

    #[test]
    fn lowercases_season() {
        assert_suggestion_result(
            "En Verano hace calor.",
            SpanishSeasonCase,
            "En verano hace calor.",
        );
    }

    #[test]
    fn lowercases_title() {
        assert_suggestion_result(
            "El Presidente habló.",
            SpanishTitleCase,
            "El presidente habló.",
        );
    }

    #[test]
    fn lowercases_title_feminine() {
        assert_suggestion_result(
            "La Presidenta habló.",
            SpanishTitleCase,
            "La presidenta habló.",
        );
    }

    #[test]
    fn lowercases_honorific() {
        assert_suggestion_result(
            "Ayer vino el Señor García.",
            SpanishTitleCase,
            "Ayer vino el señor García.",
        );
    }

    #[test]
    fn lowercases_acronym() {
        assert_suggestion_result("El SIDA es grave.", SpanishAcronymCase, "El sida es grave.");
    }

    #[test]
    fn lowercases_ovni() {
        assert_suggestion_result("Vimos un OVNI.", SpanishAcronymCase, "Vimos un ovni.");
    }

    #[test]
    fn no_lint_for_uppercase_acronym_initialism() {
        assert_lint_count("La ONU es importante.", SpanishAcronymCase, 0);
    }
}
