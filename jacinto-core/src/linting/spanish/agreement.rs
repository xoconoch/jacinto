use crate::{CharStringExt, DictWordMetadata, Gender, GrammaticalNumber, Person, Token};

/// A subject found around a verb.
#[derive(Debug, Clone, Copy)]
pub(super) struct Subject {
    pub index: usize,
    pub person: Option<Person>,
    pub number: GrammaticalNumber,
    pub gender: Option<Gender>,
    pub is_noun: bool,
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
    ) || metadata(token).is_some_and(|meta| meta.determiner.is_some())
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

fn noun_is_in_subject_position(words: &[&Token], index: usize, source: &[char]) -> bool {
    let start = if index > 0 && is_determiner(words[index - 1], source) {
        index - 1
    } else if index > 1 && is_adjective(words[index - 1]) && is_determiner(words[index - 2], source)
    {
        index - 2
    } else {
        index
    };

    if start == 0 {
        return true;
    }

    if verb_agreement(words[start - 1]).is_some()
        || metadata(words[start - 1])
            .and_then(|meta| meta.verb)
            .and_then(|verb| verb.spanish)
            .is_some()
    {
        return false;
    }

    if is_preposition(words[start - 1]) {
        return false;
    }

    true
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
    let number = meta
        .and_then(|meta| meta.grammatical_number)
        .unwrap_or_else(|| {
            if lower.last() == Some(&'s') {
                GrammaticalNumber::Plural
            } else {
                GrammaticalNumber::Singular
            }
        });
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

fn coordinated_subject(words: &[&Token], index: usize, source: &[char]) -> Option<Subject> {
    if index < 2 || !word_is(words[index - 1], source, "y") {
        return None;
    }

    let second = words[index];
    let first = if is_noun(words[index - 2])
        || subject_from_pronoun(words[index - 2], source, index - 2).is_some()
    {
        Some(index - 2)
    } else if index >= 3 && is_determiner(words[index - 2], source) && is_noun(words[index - 3]) {
        Some(index - 3)
    } else {
        None
    }?;

    let first_pronoun = subject_from_pronoun(words[first], source, first);
    let second_pronoun = subject_from_pronoun(second, source, index);
    let first_gender = first_pronoun
        .and_then(|subject| subject.gender)
        .or_else(|| subject_from_noun(words, first, source).and_then(|subject| subject.gender));
    let second_gender = second_pronoun
        .and_then(|subject| subject.gender)
        .or_else(|| subject_from_noun(words, index, source).and_then(|subject| subject.gender));
    let gender = match (first_gender, second_gender) {
        (Some(Gender::Feminine), Some(Gender::Feminine)) => Some(Gender::Feminine),
        (Some(Gender::Masculine), _) | (_, Some(Gender::Masculine)) => Some(Gender::Masculine),
        _ => None,
    };

    let first_person = first_pronoun.and_then(|subject| subject.person);
    let second_person = second_pronoun.and_then(|subject| subject.person);
    let person = match (first_person, second_person) {
        (Some(Person::First), _) | (_, Some(Person::First)) => Some(Person::First),
        (Some(Person::Second), Some(Person::Second)) => Some(Person::Second),
        (Some(Person::Second), Some(Person::Third))
        | (Some(Person::Third), Some(Person::Second)) => None,
        (Some(Person::Third), Some(Person::Third)) => Some(Person::Third),
        _ => Some(Person::Third),
    };

    Some(Subject {
        index,
        person,
        number: GrammaticalNumber::Plural,
        gender,
        is_noun: is_noun(words[first]) || is_noun(second),
    })
}

/// Find the subject immediately before a verb, crossing object relative
/// clauses and prepositional complements conservatively.
pub(super) fn subject_before(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
) -> Option<Subject> {
    if verb_index == 0 {
        return None;
    }

    let limit = verb_index.saturating_sub(14);
    for index in (limit..verb_index).rev() {
        if index + 1 < words.len() && sentence_boundary(source, words[index], words[index + 1]) {
            break;
        }

        if let Some(subject) = coordinated_subject(words, index, source) {
            return Some(subject);
        }

        if let Some(subject) = subject_from_pronoun(words[index], source, index) {
            return Some(subject);
        }

        if is_relative_pronoun(words[index], source) {
            continue;
        }

        if is_noun(words[index])
            && !is_adjective(words[index])
            && !inside_prepositional_phrase(words, index, source)
        {
            if noun_is_in_subject_position(words, index, source) {
                if let Some(subject) = subject_from_noun(words, index, source) {
                    return Some(subject);
                }
            } else {
                break;
            }
        }

        if verb_agreement(words[index]).is_some() {
            // Only cross a relative-clause verb when it is directly introduced
            // by `que`/`quien` (object relatives), not when it has its own
            // explicit subject.
            let relative_before = index > 0 && is_relative_pronoun(words[index - 1], source);
            let relative_two_before = index > 1 && is_relative_pronoun(words[index - 2], source);
            if relative_before || relative_two_before {
                continue;
            }
            break;
        }
    }

    None
}

/// Find a postverbal subject in inverted constructions.
pub(super) fn subject_after(
    words: &[&Token],
    verb_index: usize,
    source: &[char],
) -> Option<Subject> {
    if verb_index > 0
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

        if let Some(subject) = subject_from_pronoun(words[index], source, index) {
            return Some(subject);
        }

        if is_preposition(words[index]) {
            return None;
        }

        if is_noun(words[index])
            && !is_adjective(words[index])
            && !inside_prepositional_phrase(words, index, source)
            && (index == 0 || !is_adjective(words[index - 1]))
            && let Some(subject) = subject_from_noun(words, index, source)
        {
            return Some(subject);
        }

        if verb_agreement(words[index]).is_some() && !is_adjective(words[index]) {
            break;
        }
    }

    None
}
