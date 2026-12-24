use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{is_adverb, subject_before, word_in, word_is};
use crate::{CharStringExt, Document, Token, TokenStringExt};

static SER_ESTAR: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_ser_estar.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (ser, estar) = line.split_once('\t')?;
            Some((ser.chars().collect(), estar))
        })
        .collect()
});

static ESTAR_SER: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_ser_estar.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (ser, estar) = line.split_once('\t')?;
            Some((estar.chars().collect(), ser))
        })
        .collect()
});

/// Adjectives that describe a state and normally take `estar`.
static STATE_ADJECTIVES: &[&str] = &[
    "cansado",
    "cansada",
    "cansados",
    "cansadas",
    "enfermo",
    "enferma",
    "enfermos",
    "enfermas",
    "contento",
    "contenta",
    "contentos",
    "contentas",
    "enfadado",
    "enfadada",
    "enfadados",
    "enfadadas",
    "enojado",
    "enojada",
    "enojados",
    "enojadas",
    "preocupado",
    "preocupada",
    "preocupados",
    "preocupadas",
    "ocupado",
    "ocupada",
    "ocupados",
    "ocupadas",
    "muerto",
    "muerta",
    "muertos",
    "muertas",
    "vivo",
    "viva",
    "vivos",
    "vivas",
    "roto",
    "rota",
    "rotos",
    "rotas",
    "abierto",
    "abierta",
    "abiertos",
    "abiertas",
    "cerrado",
    "cerrada",
    "cerrados",
    "cerradas",
    "lleno",
    "llena",
    "llenos",
    "llenas",
    "vacío",
    "vacía",
    "vacíos",
    "vacías",
    "limpio",
    "limpia",
    "limpios",
    "limpias",
    "sucio",
    "sucia",
    "sucios",
    "sucias",
    "seco",
    "seca",
    "secos",
    "secas",
    "mojado",
    "mojada",
    "mojados",
    "mojadas",
    "caliente",
    "calientes",
    "frío",
    "fría",
    "fríos",
    "frías",
    "despierto",
    "despierta",
    "despiertos",
    "despiertas",
    "dormido",
    "dormida",
    "dormidos",
    "dormidas",
    "embarazada",
    "embarazadas",
    "sorprendido",
    "sorprendida",
    "sorprendidos",
    "sorprendidas",
    "asustado",
    "asustada",
    "asustados",
    "asustadas",
    "avergonzado",
    "avergonzada",
    "avergonzados",
    "avergonzadas",
    "orgulloso",
    "orgullosa",
    "orgullosos",
    "orgullosas",
    "agotado",
    "agotada",
    "agotados",
    "agotadas",
    "harto",
    "harta",
    "hartos",
    "hartas",
    "satisfecho",
    "satisfecha",
    "satisfechos",
    "satisfechas",
    "decepcionado",
    "decepcionada",
    "decepcionados",
    "decepcionadas",
    "enamorado",
    "enamorada",
    "enamorados",
    "enamoradas",
    "casado",
    "casada",
    "casados",
    "casadas",
    "soltero",
    "soltera",
    "solteros",
    "solteras",
];

/// Professions and roles that identify what someone is, not how they are.
static PROFESSIONS: &[&str] = &[
    "médico",
    "médica",
    "médicos",
    "médicas",
    "abogado",
    "abogada",
    "abogados",
    "abogadas",
    "profesor",
    "profesora",
    "profesores",
    "profesoras",
    "ingeniero",
    "ingeniera",
    "ingenieros",
    "ingenieras",
    "estudiante",
    "estudiantes",
    "arquitecto",
    "arquitecta",
    "arquitectos",
    "arquitectas",
    "enfermero",
    "enfermera",
    "enfermeros",
    "enfermeras",
    "periodista",
    "periodistas",
    "escritor",
    "escritora",
    "escritores",
    "escritoras",
    "actor",
    "actriz",
    "actores",
    "actrices",
    "músico",
    "música",
    "músicos",
    "músicas",
    "pintor",
    "pintora",
    "pintores",
    "pintoras",
    "cocinero",
    "cocinera",
    "cocineros",
    "cocineras",
    "camarero",
    "camarera",
    "camareros",
    "camareras",
    "policía",
    "policías",
    "bombero",
    "bombera",
    "bomberos",
    "bomberas",
    "soldado",
    "soldados",
    "funcionario",
    "funcionaria",
    "funcionarios",
    "funcionarias",
    "empresario",
    "empresaria",
    "empresarios",
    "empresarias",
    "político",
    "política",
    "políticos",
    "políticas",
    "científico",
    "científica",
    "científicos",
    "científicas",
    "investigador",
    "investigadora",
    "investigadores",
    "investigadoras",
    "programador",
    "programadora",
    "programadores",
    "programadoras",
    "desarrollador",
    "desarrolladora",
    "desarrolladores",
    "desarrolladoras",
    "contable",
    "contables",
    "secretario",
    "secretaria",
    "secretarios",
    "secretarias",
    "recepcionista",
    "recepcionistas",
    "dependiente",
    "dependientes",
];

static EVALUATIVE_ADVERBS: &[&str] = &["bien", "mal"];

fn replacement_for(
    word: &Token,
    source: &[char],
    map: &HashMap<Vec<char>, &'static str>,
) -> Option<&'static str> {
    let lower = word.get_ch(source).to_lower();
    map.get(lower.as_ref()).copied()
}

/// Checks core `ser` vs `estar` distinctions: states with `ser`, professions
/// with `estar`, and evaluative adverbs.
pub struct SpanishSerEstar;

impl Linter for SpanishSerEstar {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let Some(next) = words.get(index + 1) else {
                    continue;
                };

                if word_in(next, source, EVALUATIVE_ADVERBS) {
                    // `Es bien sabido`, `es bien cierto`: `bien` modifies the
                    // following adjective, not the copula.
                    if let Some(after) = words.get(index + 2)
                        && (super::agreement::is_adjective(after)
                            || super::agreement::is_adverb(after)
                            || after
                                .kind
                                .as_word()
                                .and_then(|word| word.as_ref())
                                .and_then(|meta| meta.verb)
                                .is_some())
                    {
                        continue;
                    }
                    let Some(replacement) = replacement_for(word, source, &SER_ESTAR) else {
                        continue;
                    };
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            word.get_ch(source),
                        )],
                        message: "Con `bien`, `mal`, `mejor` o `peor` se usa `estar`.".to_owned(),
                        ..Default::default()
                    });
                    continue;
                }

                // ser + state adjective, but only with an explicit subject so
                // impersonal `es cansado trabajar` is left alone.
                let mut adjective_index = index + 1;
                while adjective_index < words.len() && is_adverb(words[adjective_index]) {
                    adjective_index += 1;
                }
                if let Some(adjective) = words.get(adjective_index)
                    && word_in(adjective, source, STATE_ADJECTIVES)
                    && let Some(replacement) = replacement_for(word, source, &SER_ESTAR)
                    && subject_before(&words, index, source).is_some()
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            word.get_ch(source),
                        )],
                        message: "Los estados se expresan con `estar`, no con `ser`.".to_owned(),
                        ..Default::default()
                    });
                    continue;
                }

                // estar + profession (without `de`).
                if word_in(next, source, PROFESSIONS)
                    && !word_is(word, source, "de")
                    && let Some(replacement) = replacement_for(word, source, &ESTAR_SER)
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            word.get_ch(source),
                        )],
                        message: "La profesión o identidad se expresa con `ser`, no con `estar`."
                            .to_owned(),
                        ..Default::default()
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `ser` y `estar`: estados, profesiones y adverbios evaluativos."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSerEstar;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_es_cansado() {
        assert_suggestion_result("Él es cansado.", SpanishSerEstar, "Él está cansado.");
    }

    #[test]
    fn corrects_son_contentos() {
        assert_suggestion_result(
            "Ellos son contentos.",
            SpanishSerEstar,
            "Ellos están contentos.",
        );
    }

    #[test]
    fn corrects_es_enfermo() {
        assert_suggestion_result(
            "Mi padre es enfermo.",
            SpanishSerEstar,
            "Mi padre está enfermo.",
        );
    }

    #[test]
    fn corrects_esta_medico() {
        assert_suggestion_result("Estoy médico.", SpanishSerEstar, "Soy médico.");
    }

    #[test]
    fn corrects_estan_profesores() {
        assert_suggestion_result("Están profesores.", SpanishSerEstar, "Son profesores.");
    }

    #[test]
    fn corrects_es_bien() {
        assert_suggestion_result("Es bien.", SpanishSerEstar, "Está bien.");
    }

    #[test]
    fn corrects_es_mal() {
        assert_suggestion_result("Es mal.", SpanishSerEstar, "Está mal.");
    }

    #[test]
    fn no_lint_for_esta_cansado() {
        assert_lint_count("Él está cansado.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_es_medico() {
        assert_lint_count("Soy médico.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_esta_de_medico() {
        assert_lint_count("Está de médico.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_impersonal_es_cansado_trabajar() {
        assert_lint_count("Es cansado trabajar.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_bien_sabido() {
        assert_lint_count("Es bien sabido que llueve.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_es_mejor() {
        assert_lint_count("Es mejor esperar.", SpanishSerEstar, 0);
    }

    #[test]
    fn no_lint_for_inherent_adjective() {
        assert_lint_count("Ella es inteligente.", SpanishSerEstar, 0);
    }
}
