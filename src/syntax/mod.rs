//! Lightweight Spanish syntax used by agreement rules.
//!
//! This is deliberately a shallow analyzer: it builds noun/preposition/adjective
//! phrases, finds their heads, segments clauses and groups coordinated phrases.
//! It does not attempt a full dependency parse. When the structure is ambiguous,
//! callers should abstain rather than guess.

use crate::pos::brill::UPOS;

use crate::{CharStringExt, Gender, GrammaticalNumber, Person, Token};

/// A phrase found in a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phrase {
    pub kind: PhraseKind,
    /// Inclusive start word index.
    pub start: usize,
    /// Exclusive end word index.
    pub end: usize,
    /// Head word index, when the phrase has a nominal head.
    pub head: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhraseKind {
    Noun,
    Preposition,
    Adjective,
}

/// A group of coordinated phrases such as `lengua y cultura`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coordination {
    /// Inclusive start word index.
    pub start: usize,
    /// Exclusive end word index.
    pub end: usize,
    /// Head word index for each conjunct.
    pub heads: Vec<usize>,
    pub number: GrammaticalNumber,
    pub gender: Option<Gender>,
    pub person: Option<Person>,
    /// `su vegetación y paisaje`: one determiner can mean one entity or two.
    pub ambiguous_single_determiner: bool,
}

/// A subject candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subject {
    pub head: usize,
    pub number: GrammaticalNumber,
    pub gender: Option<Gender>,
    pub person: Option<Person>,
    pub is_noun: bool,
}

/// A clause span (inclusive start, exclusive end).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clause {
    pub start: usize,
    pub end: usize,
}

static SUBORDINATORS: &[&str] = &[
    "que", "quien", "quienes", "cual", "cuales", "cuando", "mientras", "porque", "aunque", "si",
    "como", "donde", "adonde", "pues", "sino", "pero",
];

static TIME_NOUNS: &[&str] = &[
    "vez",
    "veces",
    "día",
    "días",
    "año",
    "años",
    "mes",
    "meses",
    "semana",
    "semanas",
    "momento",
    "momentos",
    "ocasión",
    "ocasiones",
    "época",
    "épocas",
    "siglo",
    "siglos",
];

fn metadata(token: &Token) -> Option<&crate::DictWordMetadata> {
    token.kind.as_word()?.as_ref()
}

fn word_is(token: &Token, source: &[char], word: &str) -> bool {
    token.get_ch(source).to_lower().as_ref().eq_str(word)
}

fn word_in(token: &Token, source: &[char], words: &[&str]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(words)
}

fn pos(token: &Token) -> Option<UPOS> {
    metadata(token).and_then(|meta| meta.pos_tag)
}

fn is_noun(token: &Token) -> bool {
    token.kind.is_noun() || matches!(pos(token), Some(UPOS::NOUN | UPOS::PROPN))
}

fn is_proper(token: &Token) -> bool {
    token.kind.is_proper_noun() || pos(token) == Some(UPOS::PROPN)
}

fn is_pronoun(token: &Token) -> bool {
    token.kind.is_pronoun()
}

fn is_adjective(token: &Token) -> bool {
    token.kind.is_adjective()
}

fn is_determiner(token: &Token) -> bool {
    token.kind.is_determiner()
}

fn is_adverb(token: &Token) -> bool {
    token.kind.is_adverb()
}

fn is_number(token: &Token) -> bool {
    token.kind.is_number() || pos(token) == Some(UPOS::NUM)
}

fn is_preposition(token: &Token, source: &[char]) -> bool {
    token.kind.is_preposition()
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

fn is_de(token: &Token, source: &[char]) -> bool {
    word_is(token, source, "de") || word_is(token, source, "del")
}

fn is_coordinator(token: &Token, source: &[char]) -> bool {
    word_in(token, source, &["y", "e", "o", "u", "ni"])
}

fn is_nominal_component(token: &Token) -> bool {
    is_noun(token)
        || is_pronoun(token)
        || is_adjective(token)
        || is_determiner(token)
        || is_number(token)
}

fn is_clitic_pronoun(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
        ],
    )
}

fn is_relative_pronoun(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "que", "quien", "quienes", "cual", "cuales", "cuyo", "cuya", "cuyos", "cuyas",
        ],
    )
}

fn is_finite_verb(token: &Token) -> bool {
    metadata(token)
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite.is_none() && spanish.person.is_some())
}

fn has_comma(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start].contains(&',')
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

fn noun_number(token: &Token, source: &[char]) -> Option<GrammaticalNumber> {
    if let Some(number) = metadata(token).and_then(|meta| meta.grammatical_number) {
        return Some(number);
    }
    if is_proper(token) {
        return Some(GrammaticalNumber::Singular);
    }
    let lower = token.get_ch(source).to_lower();
    if lower.last() == Some(&'s') {
        Some(GrammaticalNumber::Plural)
    } else {
        Some(GrammaticalNumber::Singular)
    }
}

fn noun_gender(token: &Token) -> Option<Gender> {
    metadata(token).and_then(|meta| meta.gender)
}

fn person(token: &Token, source: &[char]) -> Option<Person> {
    token.kind.get_pronoun_person().or_else(|| {
        let lower = token.get_ch(source).to_lower();
        let text = lower.as_ref();
        if text.eq_str("yo") {
            Some(Person::First)
        } else if text.eq_str("tú") {
            Some(Person::Second)
        } else if text.eq_str("él")
            || text.eq_str("ella")
            || text.eq_str("usted")
            || text.eq_str("ellos")
            || text.eq_str("ellas")
            || text.eq_str("ustedes")
        {
            Some(Person::Third)
        } else if text.eq_str("nosotros") || text.eq_str("nosotras") {
            Some(Person::First)
        } else if text.eq_str("vosotros") || text.eq_str("vosotras") {
            Some(Person::Second)
        } else {
            None
        }
    })
}

fn find_head(words: &[&Token], start: usize, end: usize, source: &[char]) -> Option<usize> {
    let mut first_de = None;
    for (i, word) in words.iter().enumerate().take(end).skip(start) {
        if is_de(word, source) {
            first_de = Some(i);
            break;
        }
    }

    let limit = first_de.unwrap_or(end);
    let mut proper_heads = Vec::new();
    for i in (start..limit).rev() {
        let word = words[i];
        if is_noun(word) || is_pronoun(word) {
            if is_proper(word) {
                proper_heads.push(i);
            } else {
                return Some(i);
            }
        }
    }
    if let Some(head) = proper_heads.last().copied() {
        return Some(head);
    }

    // `una de ellas`, `uno de los libros`: the determiner/numeral is the head.
    if first_de.is_some()
        && let Some(first) = words.get(start)
        && (is_determiner(first) || is_number(first))
    {
        return Some(start);
    }

    // No head before `de`; allow the complement to provide one.
    (limit..end)
        .rev()
        .find(|&i| is_noun(words[i]) || is_pronoun(words[i]))
}

/// Shallow syntactic analysis for one sentence.
pub struct SentenceSyntax<'a> {
    words: &'a [&'a Token],
    source: &'a [char],
    phrases: Vec<Phrase>,
    coordinations: Vec<Coordination>,
    phrase_at: Vec<Option<usize>>,
}

impl<'a> SentenceSyntax<'a> {
    pub fn new(words: &'a [&'a Token], source: &'a [char]) -> Self {
        let mut syntax = Self {
            words,
            source,
            phrases: Vec::new(),
            coordinations: Vec::new(),
            phrase_at: Vec::new(),
        };
        syntax.build_phrases();
        syntax.build_coordinations();
        syntax
    }

    fn build_phrases(&mut self) {
        let mut i = 0;
        while i < self.words.len() {
            let start = i;
            if is_preposition(self.words[i], self.source) {
                i += 1;
                while i < self.words.len()
                    && is_nominal_component(self.words[i])
                    && (i == start || !has_comma(self.source, self.words[i - 1], self.words[i]))
                {
                    i += 1;
                }
                let head = find_head(self.words, start + 1, i, self.source);
                self.phrases.push(Phrase {
                    kind: PhraseKind::Preposition,
                    start,
                    end: i,
                    head,
                });
                continue;
            }

            if is_nominal_component(self.words[i]) {
                while i < self.words.len()
                    && (is_nominal_component(self.words[i]) || is_de(self.words[i], self.source))
                    && (i == start || !has_comma(self.source, self.words[i - 1], self.words[i]))
                {
                    i += 1;
                }
                let head = find_head(self.words, start, i, self.source);
                let kind = if head.is_some() {
                    PhraseKind::Noun
                } else {
                    PhraseKind::Adjective
                };
                self.phrases.push(Phrase {
                    kind,
                    start,
                    end: i,
                    head,
                });
                continue;
            }

            i += 1;
        }

        self.phrase_at = vec![None; self.words.len()];
        for (index, phrase) in self.phrases.iter().enumerate() {
            for slot in &mut self.phrase_at[phrase.start..phrase.end] {
                *slot = Some(index);
            }
        }
    }

    fn build_coordinations(&mut self) {
        for i in 1..self.words.len().saturating_sub(1) {
            if !is_coordinator(self.words[i], self.source) {
                continue;
            }
            let left = self.phrase_at.get(i - 1).and_then(|index| *index);
            let right = self.phrase_at.get(i + 1).and_then(|index| *index);
            let (Some(left), Some(right)) = (left, right) else {
                continue;
            };
            let left = self.phrases[left];
            let right = self.phrases[right];
            if left.end != i || right.start != i + 1 {
                continue;
            }
            let (Some(left_head), Some(right_head)) = (left.head, right.head) else {
                continue;
            };

            let left_det = is_determiner(self.words[left.start]);
            let right_det = is_determiner(self.words[right.start]);
            let ambiguous = left_det != right_det;

            let left_gender = noun_gender(self.words[left_head]);
            let right_gender = noun_gender(self.words[right_head]);
            let gender = match (left_gender, right_gender) {
                (Some(Gender::Masculine), _) | (_, Some(Gender::Masculine)) => {
                    Some(Gender::Masculine)
                }
                (Some(Gender::Feminine), Some(Gender::Feminine)) => Some(Gender::Feminine),
                _ => None,
            };

            let left_person = person(self.words[left_head], self.source);
            let right_person = person(self.words[right_head], self.source);
            let person = match (left_person, right_person) {
                (Some(Person::First), _) | (_, Some(Person::First)) => Some(Person::First),
                (Some(Person::Second), Some(Person::Second)) => Some(Person::Second),
                (Some(Person::Second), Some(Person::Third))
                | (Some(Person::Third), Some(Person::Second)) => None,
                (Some(Person::Third), Some(Person::Third)) => Some(Person::Third),
                (None, None) => Some(Person::Third),
                _ => None,
            };

            self.coordinations.push(Coordination {
                start: left.start,
                end: right.end,
                heads: vec![left_head, right_head],
                number: GrammaticalNumber::Plural,
                gender,
                person,
                ambiguous_single_determiner: ambiguous,
            });
        }
    }

    pub fn phrases(&self) -> &[Phrase] {
        &self.phrases
    }

    pub fn coordinations(&self) -> &[Coordination] {
        &self.coordinations
    }

    pub fn phrase_containing(&self, word: usize) -> Option<&Phrase> {
        self.phrase_at
            .get(word)
            .and_then(|index| *index)
            .and_then(|index| self.phrases.get(index))
    }

    /// Clause bounds around a word, using subordinators and relative pronouns.
    pub fn clause_containing(&self, word: usize) -> Clause {
        let mut start = 0;
        for i in (0..word).rev() {
            if word_in(self.words[i], self.source, SUBORDINATORS) {
                start = i;
                break;
            }
        }
        let mut end = self.words.len();
        for i in (word + 1)..self.words.len() {
            if word_in(self.words[i], self.source, SUBORDINATORS) {
                end = i;
                break;
            }
        }
        Clause { start, end }
    }

    fn subject_from_head(&self, head: usize) -> Subject {
        let word = self.words[head];
        Subject {
            head,
            number: noun_number(word, self.source).unwrap_or(GrammaticalNumber::Singular),
            gender: noun_gender(word),
            person: if is_pronoun(word) {
                person(word, self.source)
            } else {
                Some(Person::Third)
            },
            is_noun: is_noun(word),
        }
    }

    fn is_adverbial_np(&self, phrase: &Phrase) -> bool {
        phrase
            .head
            .is_some_and(|head| word_in(self.words[head], self.source, TIME_NOUNS))
    }

    /// Find the subject of a finite verb.
    pub fn subject_of(&self, verb: usize) -> Option<Subject> {
        let clause = self.clause_containing(verb);

        // If a coordination with a single determiner reaches the verb, the
        // reading is ambiguous (`su vegetación y paisaje`). Abstain.
        if self.coordinations.iter().any(|coordination| {
            coordination.ambiguous_single_determiner
                && coordination.start >= clause.start
                && coordination.end <= verb
        }) {
            return None;
        }

        // Coordinated subjects before the verb.
        for coordination in &self.coordinations {
            if coordination.start >= clause.start
                && coordination.end <= verb
                && !coordination.ambiguous_single_determiner
            {
                let head = *coordination.heads.last()?;
                return Some(Subject {
                    head,
                    number: coordination.number,
                    gender: coordination.gender,
                    person: coordination.person,
                    is_noun: true,
                });
            }
        }

        // Closest noun phrase before the verb.
        let preverbal = self
            .phrases
            .iter()
            .filter(|phrase| {
                phrase.kind == PhraseKind::Noun
                    && phrase.head.is_some()
                    && phrase.start >= clause.start
                    && phrase.end <= verb
                    && !self.is_adverbial_np(phrase)
                    && !(phrase.start > 0
                        && is_coordinator(self.words[phrase.start - 1], self.source))
                    && phrase.head.is_some_and(|head| {
                        !is_clitic_pronoun(self.words[head], self.source)
                            && !is_relative_pronoun(self.words[head], self.source)
                    })
            })
            .max_by_key(|phrase| phrase.end);
        if let Some(phrase) = preverbal
            && let Some(head) = phrase.head
        {
            return Some(self.subject_from_head(head));
        }

        // Postverbal subject: `llegaron los niños`, `son más los filósofos`.
        let postverbal = self
            .phrases
            .iter()
            .filter(|phrase| {
                phrase.kind == PhraseKind::Noun
                    && phrase.head.is_some()
                    && phrase.start > verb
                    && phrase.end <= clause.end
                    && phrase.head.is_some_and(|head| {
                        !is_clitic_pronoun(self.words[head], self.source)
                            && !is_relative_pronoun(self.words[head], self.source)
                    })
            })
            .min_by_key(|phrase| phrase.start);
        if let Some(phrase) = postverbal
            && let Some(head) = phrase.head
        {
            return Some(self.subject_from_head(head));
        }

        // Relative antecedent: `las casas que es blanca`.
        let antecedent = self
            .phrases
            .iter()
            .filter(|phrase| {
                phrase.kind == PhraseKind::Noun
                    && phrase.head.is_some()
                    && phrase.end <= clause.start
            })
            .max_by_key(|phrase| phrase.end);
        antecedent
            .and_then(|phrase| phrase.head)
            .map(|head| self.subject_from_head(head))
    }

    /// Find the noun that an adjective modifies.
    pub fn modifier_target(&self, adjective: usize) -> Option<usize> {
        if let Some(phrase) = self.phrase_containing(adjective)
            && let Some(head) = phrase.head
            && head != adjective
        {
            return Some(head);
        }

        let before = (0..adjective)
            .rev()
            .find(|index| is_noun(self.words[*index]) || is_pronoun(self.words[*index]));
        let after = ((adjective + 1)..self.words.len())
            .find(|index| is_noun(self.words[*index]) || is_pronoun(self.words[*index]));

        match (before, after) {
            (Some(before), Some(after)) => {
                let adjective_number =
                    metadata(self.words[adjective]).and_then(|meta| meta.grammatical_number);
                let after_number = noun_number(self.words[after], self.source);
                if adjective_number.is_some() && adjective_number == after_number {
                    Some(after)
                } else {
                    Some(before)
                }
            }
            (Some(before), None) => Some(before),
            (None, Some(after)) => Some(after),
            (None, None) => None,
        }
    }

    /// Return the head noun of an appositive adjective, if it is comma-delimited.
    pub fn appositive_head(&self, adjective: usize) -> Option<usize> {
        let mut phrase_start = adjective;
        while phrase_start > 0 && is_adverb(self.words[phrase_start - 1]) {
            phrase_start -= 1;
        }
        let previous = phrase_start.checked_sub(1)?;
        let next = adjective + 1;
        let previous_word = self.words.get(previous)?;
        let adjective_word = self.words.get(phrase_start)?;
        if !has_comma(self.source, previous_word, adjective_word) {
            return None;
        }

        // Allow a coordinated appositive: `cansado y hambriento,`.
        let mut last = adjective;
        let mut cursor = next;
        while cursor + 1 < self.words.len()
            && is_coordinator(self.words[cursor], self.source)
            && is_adjective(self.words[cursor + 1])
        {
            last = cursor + 1;
            cursor += 2;
        }
        if let Some(after) = self.words.get(last + 1)
            && !has_comma(self.source, self.words[last], after)
        {
            return None;
        }

        let phrase = self
            .phrases
            .iter()
            .filter(|phrase| {
                phrase.kind == PhraseKind::Noun && phrase.end <= adjective && phrase.head.is_some()
            })
            .max_by_key(|phrase| phrase.end)?;
        phrase.head
    }
}

#[cfg(test)]
mod tests {
    use super::{PhraseKind, SentenceSyntax};
    use crate::{Document, GrammaticalNumber, TokenStringExt};

    #[test]
    fn finds_noun_phrase_heads() {
        let document = Document::new_plain_english_curated("La casa de los niños es grande.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert!(
            syntax
                .phrases()
                .iter()
                .any(|phrase| phrase.kind == PhraseKind::Noun && phrase.head == Some(1))
        );
    }

    #[test]
    fn coordinates_two_nouns() {
        let document = Document::new_plain_english_curated("La lengua y la cultura cambian.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        let coordination = syntax.coordinations().first().unwrap();
        assert_eq!(coordination.number, GrammaticalNumber::Plural);
        assert_eq!(coordination.heads.len(), 2);
    }

    #[test]
    fn abstains_on_single_determiner_coordination() {
        let document = Document::new_plain_english_curated("Su vegetación y paisaje cambian.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert!(
            syntax
                .coordinations()
                .first()
                .is_some_and(|coordination| coordination.ambiguous_single_determiner)
        );
    }

    #[test]
    fn modifier_target_prefers_following_noun() {
        let document = Document::new_plain_english_curated("La campaña pequeños cambios funciona.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        let target = syntax.modifier_target(2).unwrap();
        assert_eq!(target, 3);
    }

    #[test]
    fn finds_preverbal_subject() {
        let document = Document::new_plain_english_curated("El niño juega.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert_eq!(syntax.subject_of(2).map(|subject| subject.head), Some(1));
    }

    #[test]
    fn finds_postverbal_subject() {
        let document = Document::new_plain_english_curated("Ayer llegaron los niños.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert_eq!(syntax.subject_of(1).map(|subject| subject.head), Some(3));
    }

    #[test]
    fn skips_adverbial_cada_vez() {
        let document = Document::new_plain_english_curated("Cada vez son más los filósofos.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert_eq!(syntax.subject_of(2).map(|subject| subject.head), Some(5));
    }

    #[test]
    fn appositive_requires_closing_comma() {
        let document = Document::new_plain_english_curated("La niña, cansada, durmió.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert_eq!(syntax.appositive_head(2), Some(1));

        let document = Document::new_plain_english_curated("La niña, cansada durmió.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        let syntax = SentenceSyntax::new(&words, document.get_source());
        assert_eq!(syntax.appositive_head(2), None);
    }
}
