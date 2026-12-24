use crate::pos::brill::UPOS;
use crate::{
    CharStringExt, DictWordMetadata, Gender, GrammaticalNumber, NonFiniteVerbForm, Person, Token,
};

/// A subject found around a verb.
#[derive(Debug, Clone, Copy)]
pub(super) struct Subject {
    pub index: usize,
    pub person: Option<Person>,
    pub number: GrammaticalNumber,
    pub gender: Option<Gender>,
    pub is_noun: bool,
}

/// Singular/plural pairs for affection verbs that take a dative experiencer
/// and a postverbal subject, as in `me sorprenden los límites`.
pub(super) static PSYCH_VERB_PAIRS: &[(&str, &str)] = &[
    ("gusta", "gustan"),
    ("encanta", "encantan"),
    ("duele", "duelen"),
    ("interesa", "interesan"),
    ("falta", "faltan"),
    ("molesta", "molestan"),
    ("importa", "importan"),
    ("sorprende", "sorprenden"),
    ("sorprendió", "sorprendieron"),
    ("sorprendía", "sorprendían"),
    ("sorprenda", "sorprendan"),
    ("sorprenderá", "sorprenderán"),
    ("sorprendería", "sorprenderían"),
];

pub(super) fn is_psych_verb(token: &Token, source: &[char]) -> bool {
    PSYCH_VERB_PAIRS.iter().any(|(singular, plural)| {
        word_is(token, source, singular) || word_is(token, source, plural)
    })
}

pub(super) fn is_dative_clitic(token: &Token, source: &[char]) -> bool {
    word_in(token, source, &["me", "te", "le", "les", "nos", "os"])
}

pub(super) fn metadata(token: &Token) -> Option<&DictWordMetadata> {
    token.kind.as_word()?.as_ref()
}

pub(super) fn word_is(token: &Token, source: &[char], word: &str) -> bool {
    token.get_ch(source).to_lower().as_ref().eq_str(word)
}

pub(super) fn word_in(token: &Token, source: &[char], words: &[&str]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(words)
}

pub(super) fn is_noun(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.noun.is_some())
}

fn is_proper_noun(token: &Token) -> bool {
    token.kind.is_proper_noun()
        || metadata(token).and_then(|meta| meta.pos_tag) == Some(UPOS::PROPN)
}

fn is_subject_noun(token: &Token) -> bool {
    is_noun(token) || is_proper_noun(token)
}

pub(super) fn is_adjective(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.adjective.is_some())
}

pub(super) fn is_adverb(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.adverb.is_some())
}

pub(super) fn is_preposition(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.preposition)
}

pub(super) fn is_determiner(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "estos",
            "estas", "ese", "esa", "esos", "esas", "aquel", "aquella", "aquellos", "aquellas",
            "mi", "mis", "tu", "tus", "su", "sus", "nuestro", "nuestra", "nuestros", "nuestras",
            "vuestro", "vuestra", "vuestros", "vuestras", "cada", "todo", "toda", "todos", "todas",
            "mucho", "mucha", "muchos", "muchas", "poco", "poca", "pocos", "pocas", "otro", "otra",
            "otros", "otras",
        ],
    ) || metadata(token).is_some_and(|meta| meta.determiner.is_some() && meta.adjective.is_none())
}

pub(super) fn is_clitic(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
        ],
    )
}

pub(super) fn is_relative_pronoun(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "que", "quien", "quienes", "cual", "cuales", "cuyo", "cuya", "cuyos", "cuyas",
        ],
    )
}

/// Words that introduce a subordinate or interrogative clause. A noun that
/// follows one of these does not belong to the main verb's subject.
fn is_clause_marker(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "que", "qué", "si", "cuando", "cuándo", "como", "cómo", "donde", "dónde", "mientras",
            "porque", "aunque", "cuanto", "cuanta", "cuantos", "cuantas", "cuánto", "cuánta",
            "cuántos", "cuántas", "quien", "quién", "quienes", "quiénes", "cual", "cuál", "cuales",
            "cuáles",
        ],
    )
}

pub(super) fn is_linking_verb(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "soy",
            "eres",
            "es",
            "somos",
            "sois",
            "son",
            "era",
            "eras",
            "éramos",
            "erais",
            "eran",
            "fui",
            "fuiste",
            "fue",
            "fuimos",
            "fuisteis",
            "fueron",
            "seré",
            "serás",
            "será",
            "seremos",
            "seréis",
            "serán",
            "sería",
            "serías",
            "seríamos",
            "seríais",
            "serían",
            "sea",
            "seas",
            "seamos",
            "seáis",
            "sean",
            "fuera",
            "fueras",
            "fuéramos",
            "fuerais",
            "fueran",
            "fuese",
            "fueses",
            "fuésemos",
            "fueseis",
            "fuesen",
            "estoy",
            "estás",
            "está",
            "estamos",
            "estáis",
            "están",
            "estaba",
            "estabas",
            "estábamos",
            "estabais",
            "estaban",
            "estuve",
            "estuviste",
            "estuvo",
            "estuvimos",
            "estuvisteis",
            "estuvieron",
            "estaré",
            "estarás",
            "estará",
            "estaremos",
            "estaréis",
            "estarán",
            "estaría",
            "estarías",
            "estaríamos",
            "estaríais",
            "estarían",
            "esté",
            "estés",
            "estemos",
            "estéis",
            "estén",
            "estuviera",
            "estuvieras",
            "estuviéramos",
            "estuvierais",
            "estuvieran",
            "estuviese",
            "estuvieses",
            "estuviésemos",
            "estuvieseis",
            "estuviesen",
            "parezco",
            "pareces",
            "parece",
            "parecemos",
            "parecéis",
            "parecen",
            "parecía",
            "parecías",
            "parecíamos",
            "parecíais",
            "parecían",
            "parecí",
            "pareciste",
            "pareció",
            "parecimos",
            "parecisteis",
            "parecieron",
            "pareceré",
            "parecerás",
            "parecerá",
            "pareceremos",
            "pareceréis",
            "parecerán",
            "parecería",
            "parecerías",
            "pareceríamos",
            "pareceríais",
            "parecerían",
            "parezca",
            "parezcas",
            "parezcamos",
            "parezcáis",
            "parezcan",
            "pareciera",
            "parecieras",
            "pareciéramos",
            "parecierais",
            "parecieran",
            "pareciese",
            "parecieses",
            "pareciésemos",
            "parecieseis",
            "pareciesen",
            "resulta",
            "resultan",
            "resultaba",
            "resultaban",
            "resultó",
            "resultaron",
            "resultará",
            "resultarán",
            "resultaría",
            "resultarían",
            "resulte",
            "resulten",
        ],
    )
}

pub(super) fn is_haber_form(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "he",
            "has",
            "ha",
            "hemos",
            "habéis",
            "han",
            "había",
            "habías",
            "habíamos",
            "habíais",
            "habían",
            "hube",
            "hubiste",
            "hubo",
            "hubimos",
            "hubisteis",
            "hubieron",
            "habré",
            "habrás",
            "habrá",
            "habremos",
            "habréis",
            "habrán",
            "habría",
            "habrías",
            "habríamos",
            "habríais",
            "habrían",
            "haya",
            "hayas",
            "hayamos",
            "hayáis",
            "hayan",
            "hubiera",
            "hubieras",
            "hubiéramos",
            "hubierais",
            "hubieran",
            "hubiese",
            "hubieses",
            "hubiésemos",
            "hubieseis",
            "hubiesen",
            "habiendo",
            "haber",
            "hay",
        ],
    )
}

/// The person/number of a finite Spanish verb.
pub(super) fn verb_mood(token: &Token) -> Option<crate::Mood> {
    metadata(token)?.verb?.spanish?.mood
}

pub(super) fn verb_tense(token: &Token) -> Option<crate::Tense> {
    metadata(token)?.verb?.spanish?.tense
}

pub(super) fn verb_agreement(token: &Token) -> Option<(Person, GrammaticalNumber)> {
    let meta = metadata(token)?;
    let spanish = meta.verb?.spanish?;
    if spanish.non_finite.is_some() {
        return None;
    }
    let person = spanish.person?;
    let number = spanish.number.or(meta.grammatical_number)?;
    Some((person, number))
}

pub(super) fn noun_agreement(token: &Token) -> Option<(Gender, GrammaticalNumber)> {
    let meta = metadata(token)?;
    meta.noun?;
    Some((meta.gender?, meta.grammatical_number?))
}

/// Infer a noun's gender and number from a productive Spanish ending.
///
/// Only unambiguous suffix classes are used. Callers should prefer dictionary
/// metadata and fall back to this when it is missing.
pub(super) fn infer_gender_number(text: &[char]) -> Option<(Gender, GrammaticalNumber)> {
    let lower = text.to_lower();
    let word: String = lower.iter().collect();
    let number = if word.ends_with("sis")
        || word.ends_with("itis")
        || word.ends_with("osis")
        || word.ends_with("triz")
    {
        GrammaticalNumber::Singular
    } else if word.ends_with('s') {
        GrammaticalNumber::Plural
    } else {
        GrammaticalNumber::Singular
    };

    const MASCULINE_SIS: &[&str] = &[
        "análisis",
        "paréntesis",
        "énfasis",
        "apocalipsis",
        "génesis",
        "éxtasis",
        "metanálisis",
    ];
    const MASCULINE_IE: &[&str] = &["pie", "pies", "alquiler"];
    const MASCULINE_UMBRE: &[&str] = &["alumbre", "alumbres"];
    const MASCULINE_DAD: &[&str] = &["abad", "abades"];
    const MASCULINE_MA: &[&str] = &[
        "problema",
        "problemas",
        "tema",
        "temas",
        "sistema",
        "sistemas",
        "poema",
        "poemas",
        "programa",
        "programas",
        "idioma",
        "idiomas",
        "clima",
        "climas",
        "drama",
        "dramas",
        "esquema",
        "esquemas",
        "síntoma",
        "síntomas",
        "telegrama",
        "telegramas",
        "panorama",
        "panoramas",
        "diploma",
        "diplomas",
        "enigma",
        "enigmas",
        "fantasma",
        "fantasmas",
        "mapa",
        "mapas",
        "planeta",
        "planetas",
    ];

    if word.ends_with("ción")
        || word.ends_with("sión")
        || word.ends_with("gión")
        || word.ends_with("dad")
        || word.ends_with("tad")
        || word.ends_with("umbre")
        || word.ends_with("ncia")
        || word.ends_with("encia")
        || word.ends_with("ancia")
        || word.ends_with("icia")
        || word.ends_with("itis")
        || word.ends_with("osis")
        || word.ends_with("triz")
    {
        if MASCULINE_DAD.contains(&word.as_str()) || MASCULINE_UMBRE.contains(&word.as_str()) {
            return Some((Gender::Masculine, number));
        }
        return Some((Gender::Feminine, number));
    }

    if word.ends_with("sis") {
        if MASCULINE_SIS.contains(&word.as_str()) {
            return Some((Gender::Masculine, number));
        }
        return Some((Gender::Feminine, number));
    }

    if word.ends_with("ie") && !MASCULINE_IE.contains(&word.as_str()) {
        return Some((Gender::Feminine, number));
    }

    if MASCULINE_MA.contains(&word.as_str()) || word.ends_with("aje") {
        return Some((Gender::Masculine, number));
    }

    None
}

/// Build a suggestion that fixes gender/number on an adjective or participle.
pub(super) fn inflect_gender_number(
    word: &[char],
    gender: Option<Gender>,
    number: GrammaticalNumber,
) -> Option<Vec<char>> {
    let text: String = word.iter().collect();

    let (stem, current_gender, current_number) = if let Some(stem) = text.strip_suffix("os") {
        (stem, Some(Gender::Masculine), GrammaticalNumber::Plural)
    } else if let Some(stem) = text.strip_suffix("as") {
        (stem, Some(Gender::Feminine), GrammaticalNumber::Plural)
    } else if let Some(stem) = text.strip_suffix('o') {
        (stem, Some(Gender::Masculine), GrammaticalNumber::Singular)
    } else if let Some(stem) = text.strip_suffix('a') {
        (stem, Some(Gender::Feminine), GrammaticalNumber::Singular)
    } else if let Some(stem) = text.strip_suffix("ces") {
        (stem, None, GrammaticalNumber::Plural)
    } else if let Some(stem) = text.strip_suffix("es") {
        (stem, None, GrammaticalNumber::Plural)
    } else if let Some(stem) = text.strip_suffix('s') {
        (stem, None, GrammaticalNumber::Plural)
    } else {
        (text.as_str(), None, GrammaticalNumber::Singular)
    };

    let needs_gender = current_gender.is_some() && gender.is_some() && current_gender != gender;
    let needs_number = current_number != number;
    if !needs_gender && !needs_number {
        return None;
    }

    if let Some(current_gender) = current_gender {
        let target_gender = gender.unwrap_or(current_gender);
        let suffix = match (target_gender, number) {
            (Gender::Masculine, GrammaticalNumber::Singular) => "o",
            (Gender::Feminine, GrammaticalNumber::Singular) => "a",
            (Gender::Masculine, GrammaticalNumber::Plural) => "os",
            (Gender::Feminine, GrammaticalNumber::Plural) => "as",
        };
        return Some(format!("{stem}{suffix}").chars().collect());
    }

    // Invariable adjectives and participles without a gendered ending: change
    // number only.
    if number == GrammaticalNumber::Plural {
        let last = text.chars().last()?;
        if "aeiouáéíóú".contains(last) {
            Some(format!("{text}s").chars().collect())
        } else if let Some(stem) = text.strip_suffix('z') {
            Some(format!("{stem}ces").chars().collect())
        } else {
            Some(format!("{text}es").chars().collect())
        }
    } else if let Some(stem) = text.strip_suffix("ces") {
        Some(format!("{stem}z").chars().collect())
    } else if let Some(stem) = text.strip_suffix("es") {
        Some(stem.chars().collect())
    } else {
        text.strip_suffix('s').map(|stem| stem.chars().collect())
    }
}

/// A conservative third-person verb number change.
pub(super) fn change_verb_number(word: &[char], plural: bool) -> Option<Vec<char>> {
    let text: String = word.iter().collect();
    if plural {
        match text.as_str() {
            "es" => return Some("son".chars().collect()),
            "fue" => return Some("fueron".chars().collect()),
            "ha" => return Some("han".chars().collect()),
            "hay" => return None,
            _ => {}
        }
        if text.len() < 3 {
            return None;
        }
        if let Some(stem) = text.strip_suffix("ió") {
            return Some(format!("{stem}ieron").chars().collect());
        }
        if let Some(stem) = text.strip_suffix("yó") {
            return Some(format!("{stem}yeron").chars().collect());
        }
        if let Some(stem) = text.strip_suffix('ó') {
            return Some(format!("{stem}aron").chars().collect());
        }
        let last = text.chars().last()?;
        if "aeiáéíóú".contains(last) {
            Some(format!("{text}n").chars().collect())
        } else {
            None
        }
    } else {
        match text.as_str() {
            "son" => return Some("es".chars().collect()),
            "fueron" => return Some("fue".chars().collect()),
            "han" => return Some("ha".chars().collect()),
            _ => {}
        }
        if let Some(stem) = text.strip_suffix("aron") {
            return Some(format!("{stem}ó").chars().collect());
        }
        if let Some(stem) = text.strip_suffix("ieron") {
            return Some(format!("{stem}ió").chars().collect());
        }
        if let Some(stem) = text.strip_suffix("yeron") {
            return Some(format!("{stem}yó").chars().collect());
        }
        text.strip_suffix('n')
            .filter(|stem| stem.chars().count() >= 2)
            .map(|stem| stem.chars().collect())
    }
}

fn determiner_number(token: &Token, source: &[char]) -> Option<GrammaticalNumber> {
    if word_in(
        token,
        source,
        &[
            "los", "las", "unos", "unas", "estos", "estas", "esos", "esas", "aquellos", "aquellas",
            "mis", "tus", "sus", "nuestros", "nuestras", "vuestros", "vuestras", "muchos",
            "muchas", "pocos", "pocas", "otros", "otras", "ambos", "ambas", "varios", "varias",
            "todos", "todas",
        ],
    ) {
        return Some(GrammaticalNumber::Plural);
    }

    if word_in(
        token,
        source,
        &[
            "el", "la", "un", "una", "este", "esta", "ese", "esa", "aquel", "aquella", "mi", "tu",
            "su", "nuestro", "nuestra", "vuestro", "vuestra", "cada", "todo", "toda", "mucho",
            "mucha", "poco", "poca", "otro", "otra", "ningún", "ninguna", "algún", "alguna",
        ],
    ) {
        return Some(GrammaticalNumber::Singular);
    }

    metadata(token).and_then(|meta| meta.grammatical_number)
}

fn is_de_preposition(token: &Token, source: &[char]) -> bool {
    word_is(token, source, "de") || word_is(token, source, "del")
}

fn is_preposition_word(token: &Token, source: &[char]) -> bool {
    is_preposition(token)
        || word_in(
            token,
            source,
            &[
                "a", "al", "ante", "bajo", "con", "contra", "de", "del", "desde", "durante", "en",
                "entre", "hacia", "hasta", "mediante", "para", "por", "según", "sin", "sobre",
                "tras",
            ],
        )
}

fn has_gap_boundary(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start].iter().any(|c| {
        matches!(
            c,
            ',' | ';' | ':' | '.' | '?' | '!' | '(' | ')' | '[' | ']' | '—' | '–'
        )
    })
}

fn is_numeral(token: &Token) -> bool {
    token.kind.is_number() || metadata(token).and_then(|meta| meta.pos_tag) == Some(UPOS::NUM)
}

fn nominal_to_left(words: &[&Token], index: usize, source: &[char]) -> bool {
    let mut cursor = index;
    while cursor > 0 {
        cursor -= 1;
        let word = words[cursor];
        if is_adjective(word) || is_numeral(word) {
            continue;
        }
        return is_subject_noun(word) || subject_from_pronoun(word, source, cursor).is_some();
    }
    false
}

fn inside_prepositional_phrase(words: &[&Token], index: usize, source: &[char]) -> bool {
    if index > 0 && is_preposition(words[index - 1]) {
        return true;
    }
    if index > 1 && is_determiner(words[index - 1], source) && is_preposition(words[index - 2]) {
        return true;
    }
    if index > 2
        && is_adjective(words[index - 1])
        && is_determiner(words[index - 2], source)
        && is_preposition(words[index - 3])
    {
        return true;
    }
    false
}

fn sentence_boundary(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start]
        .iter()
        .any(|c| matches!(c, '.' | '?' | '!' | ';' | ':'))
}

fn subject_from_noun(words: &[&Token], index: usize, source: &[char]) -> Option<Subject> {
    let text = words[index].get_ch(source);
    let lower = text.to_lower();
    let meta = metadata(words[index]);

    let inferred = infer_gender_number(text);
    // Prefer dictionary number. For unknown proper nouns, a capitalized word
    // that does not end in `-s` is safe to treat as singular; lowercase
    // unknowns ending in `-s` are ambiguous (`análisis`, `paréntesis`) and
    // must not be guessed.
    let number = meta.and_then(|meta| meta.grammatical_number).or_else(|| {
        if is_proper_noun(words[index]) {
            // Proper names are normally singular in Spanish, and guessing
            // from a final `-s` would misread names like `Santos`.
            Some(GrammaticalNumber::Singular)
        } else {
            let first = text.first()?;
            if first.is_uppercase() && lower.last() != Some(&'s') {
                Some(GrammaticalNumber::Singular)
            } else {
                None
            }
        }
    })?;
    let gender = meta
        .and_then(|meta| meta.gender)
        .or_else(|| inferred.map(|(gender, _)| gender));

    Some(Subject {
        index,
        person: Some(Person::Third),
        number,
        gender,
        is_noun: true,
    })
}

fn subject_from_pronoun(token: &Token, source: &[char], index: usize) -> Option<Subject> {
    let lower = token.get_ch(source).to_lower();
    let text = lower.as_ref();
    let (person, number, gender) = if text.eq_str("yo") {
        (Person::First, GrammaticalNumber::Singular, None)
    } else if text.eq_str("tú") {
        (Person::Second, GrammaticalNumber::Singular, None)
    } else if text.eq_str("él") {
        (
            Person::Third,
            GrammaticalNumber::Singular,
            Some(Gender::Masculine),
        )
    } else if text.eq_str("ella") {
        (
            Person::Third,
            GrammaticalNumber::Singular,
            Some(Gender::Feminine),
        )
    } else if text.eq_str("usted") {
        (Person::Third, GrammaticalNumber::Singular, None)
    } else if text.eq_str("nosotros") {
        (
            Person::First,
            GrammaticalNumber::Plural,
            Some(Gender::Masculine),
        )
    } else if text.eq_str("nosotras") {
        (
            Person::First,
            GrammaticalNumber::Plural,
            Some(Gender::Feminine),
        )
    } else if text.eq_str("vosotros") {
        (
            Person::Second,
            GrammaticalNumber::Plural,
            Some(Gender::Masculine),
        )
    } else if text.eq_str("vosotras") {
        (
            Person::Second,
            GrammaticalNumber::Plural,
            Some(Gender::Feminine),
        )
    } else if text.eq_str("ellos") {
        (
            Person::Third,
            GrammaticalNumber::Plural,
            Some(Gender::Masculine),
        )
    } else if text.eq_str("ellas") {
        (
            Person::Third,
            GrammaticalNumber::Plural,
            Some(Gender::Feminine),
        )
    } else if text.eq_str("ustedes") {
        (Person::Third, GrammaticalNumber::Plural, None)
    } else {
        return None;
    };
    Some(Subject {
        index,
        person: Some(person),
        number,
        gender,
        is_noun: false,
    })
}

fn combined_person(pronouns: &[Subject]) -> Option<Person> {
    if pronouns
        .iter()
        .any(|subject| subject.person == Some(Person::First))
    {
        Some(Person::First)
    } else if pronouns
        .iter()
        .all(|subject| subject.person == Some(Person::Second))
    {
        Some(Person::Second)
    } else if pronouns
        .iter()
        .any(|subject| subject.person == Some(Person::Second))
    {
        None
    } else {
        Some(Person::Third)
    }
}

/// Find the subject immediately before a verb by parsing the contiguous noun
/// phrase that ends there. Prepositional adjuncts, other clauses and finite
/// verbs are treated as boundaries so that an unrelated noun cannot be
/// mistaken for the subject.
pub(super) fn subject_before(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
) -> Option<Subject> {
    if verb_index == 0 {
        return None;
    }

    if has_gap_boundary(source, words[verb_index - 1], words[verb_index]) {
        return None;
    }

    let mut cursor = verb_index;
    while cursor > 0 {
        if cursor > 1 && has_gap_boundary(source, words[cursor - 2], words[cursor - 1]) {
            break;
        }
        let previous = words[cursor - 1];
        if (is_clitic(previous, source) || is_adverb(previous)) && !previous.kind.is_conjunction() {
            cursor -= 1;
        } else {
            break;
        }
    }

    if cursor > 0
        && !(cursor > 1 && word_is(words[cursor - 2], source, "y"))
        && let Some(subject) = subject_from_pronoun(words[cursor - 1], source, cursor - 1)
    {
        return Some(subject);
    }

    let mut relative = false;
    if cursor > 1
        && is_linking_verb(words[verb_index], source)
        && is_relative_pronoun(words[cursor - 2], source)
        && verb_agreement(words[cursor - 1]).is_some()
    {
        // Linking verbs can have their subject before an object relative
        // clause: `Los libros que compré son buenos`.
        cursor -= 2;
        relative = true;
    } else if cursor > 0 && is_relative_pronoun(words[cursor - 1], source) {
        // Only cross a relative pronoun for linking verbs. In other relative
        // clauses the antecedent is often an object or a distant noun, and a
        // wrong antecedent is worse than a missed lint.
        if !is_linking_verb(words[verb_index], source) {
            return None;
        }
        // If the verb has its own postverbal subject, `que` is an object
        // relative pronoun and its antecedent is not the subject.
        if subject_after_clitic(words, verb_index, source).is_some() {
            return None;
        }
        relative = true;
        cursor -= 1;
    }

    let end = cursor;
    let mut index = cursor;
    let mut nouns: Vec<usize> = Vec::new();
    let mut pronouns: Vec<Subject> = Vec::new();
    let mut determiner = None;
    let mut determiner_count = 0usize;
    let mut has_coord = false;

    while index > 0 {
        if index > 1 && has_gap_boundary(source, words[index - 2], words[index - 1]) {
            return None;
        }

        let word = words[index - 1];

        if is_determiner(word, source) {
            determiner = determiner_number(word, source).or(determiner);
            determiner_count += 1;
            index -= 1;
            // A determiner marks the left edge of the noun phrase unless it
            // belongs to a `de` complement (`la casa` in `niños de la casa`).
            let before = index.checked_sub(1).map(|i| words[i]);
            let continues_phrase = before.is_some_and(|before| {
                is_de_preposition(before, source)
                    || before.kind.is_conjunction()
                    || word_in(before, source, &["ni", "y", "o", "u"])
            });
            if !continues_phrase {
                break;
            }
            continue;
        }

        if word_is(word, source, "y") {
            let left_nominal = index >= 2 && nominal_to_left(words, index - 1, source);
            let right_nominal = index < end
                && (is_subject_noun(words[index])
                    || subject_from_pronoun(words[index], source, index).is_some());
            if left_nominal && right_nominal {
                has_coord = true;
                index -= 1;
                continue;
            }
        }

        if word.kind.is_conjunction()
            || word_in(
                word,
                source,
                &[
                    "ni", "o", "u", "pero", "sino", "aunque", "mientras", "cuando", "si", "porque",
                    "como",
                ],
            )
        {
            return None;
        }

        if is_adverb(word) {
            index -= 1;
            continue;
        }

        if is_subject_noun(word) && !is_adjective(word) {
            if subject_from_noun(words, index - 1, source).is_some() {
                nouns.push(index - 1);
            }
            index -= 1;
            continue;
        }

        if is_adjective(word) || is_numeral(word) {
            index -= 1;
            continue;
        }

        if is_de_preposition(word, source) {
            if relative {
                break;
            }
            determiner = None;
            determiner_count = 0;
            index -= 1;
            continue;
        }

        if let Some(pronoun) = subject_from_pronoun(word, source, index - 1) {
            pronouns.push(pronoun);
            index -= 1;
            continue;
        }

        break;
    }

    if nouns.is_empty() && pronouns.is_empty() {
        return None;
    }

    if index > 0 {
        let before = words[index - 1];
        let blocked = (is_preposition_word(before, source) && !is_de_preposition(before, source))
            || verb_agreement(before).is_some()
            || metadata(before).is_some_and(|meta| meta.verb.is_some())
            || word_in(
                before,
                source,
                &[
                    "pero", "sino", "aunque", "mientras", "cuando", "si", "porque", "como",
                ],
            );
        if blocked {
            return None;
        }
    }

    let number = if has_coord {
        if determiner_count == 1 {
            // `La escritora y activista` (one person) and `su vegetación y
            // paisaje` (two things) cannot be distinguished here reliably.
            return None;
        } else {
            GrammaticalNumber::Plural
        }
    } else if let Some(determiner) = determiner {
        determiner
    } else if let Some(head) = nouns.last() {
        subject_from_noun(words, *head, source)?.number
    } else {
        pronouns.last()?.number
    };

    let person = if pronouns.is_empty() {
        Some(Person::Third)
    } else {
        combined_person(&pronouns)
    };

    let subject_index = nouns
        .last()
        .copied()
        .or_else(|| pronouns.last().map(|subject| subject.index))?;
    let mut gender = pronouns.iter().find_map(|subject| subject.gender);
    if gender.is_none() {
        if has_coord {
            let mut feminine = false;
            let mut masculine = false;
            for index in &nouns {
                if let Some(subject) = subject_from_noun(words, *index, source) {
                    match subject.gender {
                        Some(Gender::Feminine) => feminine = true,
                        Some(Gender::Masculine) => masculine = true,
                        None => {}
                    }
                }
            }
            gender = if masculine {
                Some(Gender::Masculine)
            } else if feminine {
                Some(Gender::Feminine)
            } else {
                None
            };
        } else {
            gender = nouns
                .last()
                .and_then(|index| subject_from_noun(words, *index, source))
                .and_then(|subject| subject.gender);
        }
    }

    Some(Subject {
        index: subject_index,
        person,
        number,
        gender,
        is_noun: !nouns.is_empty(),
    })
}

/// Find a postverbal subject in inverted constructions.
pub(super) fn subject_after(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
) -> Option<Subject> {
    find_subject_after(words, verb_index, source, false)
}

/// Find a postverbal subject after a dative clitic, as in
/// `me sorprenden los límites`.
pub(super) fn subject_after_clitic(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
) -> Option<Subject> {
    find_subject_after(words, verb_index, source, true)
}

fn find_subject_after(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
    allow_clitic: bool,
) -> Option<Subject> {
    if !allow_clitic
        && verb_index > 0
        && (word_is(words[verb_index - 1], source, "se")
            || is_clitic(words[verb_index - 1], source))
    {
        return None;
    }

    let limit = (verb_index + 13).min(words.len().saturating_sub(1));
    for index in (verb_index + 1)..=limit {
        if index > verb_index + 1 && sentence_boundary(source, words[index - 1], words[index]) {
            break;
        }

        if is_clause_marker(words[index], source) {
            break;
        }

        if let Some(subject) = subject_from_pronoun(words[index], source, index) {
            return Some(subject);
        }

        if is_preposition(words[index]) {
            return None;
        }

        if is_subject_noun(words[index])
            && !is_adjective(words[index])
            && !inside_prepositional_phrase(words, index, source)
            && (index == 0 || !is_adjective(words[index - 1]))
            && let Some(subject) = subject_from_noun(words, index, source)
        {
            return Some(subject);
        }

        if verb_agreement(words[index]).is_some()
            || metadata(words[index])
                .and_then(|meta| meta.verb)
                .and_then(|verb| verb.spanish)
                .and_then(|spanish| spanish.non_finite)
                == Some(NonFiniteVerbForm::Infinitive)
        {
            break;
        }
    }

    None
}
