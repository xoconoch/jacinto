use std::str::FromStr;
use std::sync::LazyLock;

use crate::pos::brill::UPOS;
use esmorph::Dictionary;

use crate::{
    AdjectiveData, ConjunctionData, DeterminerData, DictWordMetadata, Gender, GrammaticalNumber,
    Mood, NonFiniteVerbForm, NounData, Person, PronounData, SpanishVerbData, Tense, VerbData,
};

static DICTIONARY: LazyLock<Option<Dictionary>> = LazyLock::new(|| Dictionary::bundled().ok());

/// Morphological information for one token, derived from esMorph.
#[derive(Debug, Clone, Default)]
pub struct MorphInfo {
    pub pos: Option<UPOS>,
    pub gender: Option<Gender>,
    pub number: Option<GrammaticalNumber>,
    pub person: Option<Person>,
    pub mood: Option<Mood>,
    pub tense: Option<Tense>,
    pub non_finite: Option<NonFiniteVerbForm>,
}

impl MorphInfo {
    fn from_analysis(dictionary: &Dictionary, analysis: &esmorph::Analysis) -> Option<Self> {
        let tag = dictionary.ud_tag(analysis.ud)?;
        let pos = UPOS::from_str(tag.pos()).ok();

        let gender = match tag.feat("Gender") {
            Some("Masc") => Some(Gender::Masculine),
            Some("Fem") => Some(Gender::Feminine),
            _ => None,
        };
        let number = match tag.feat("Number") {
            Some("Sing") => Some(GrammaticalNumber::Singular),
            Some("Plur") => Some(GrammaticalNumber::Plural),
            _ => None,
        };
        let person = match tag.feat("Person") {
            Some("1") => Some(Person::First),
            Some("2") => Some(Person::Second),
            Some("3") => Some(Person::Third),
            _ => None,
        };
        let mood = match tag.feat("Mood") {
            Some("Ind") => Some(Mood::Indicative),
            Some("Sub") => Some(Mood::Subjunctive),
            Some("Imp") => Some(Mood::Imperative),
            Some("Cnd") => Some(Mood::Conditional),
            _ => None,
        };
        let tense = match tag.feat("Tense") {
            Some("Pres") => Some(Tense::Present),
            Some("Past") => Some(Tense::Preterite),
            Some("Imp") => Some(Tense::Imperfect),
            Some("Fut") => Some(Tense::Future),
            _ => None,
        };
        let non_finite = match tag.feat("VerbForm") {
            Some("Inf") => Some(NonFiniteVerbForm::Infinitive),
            Some("Ger") => Some(NonFiniteVerbForm::Gerund),
            Some("Part") => Some(NonFiniteVerbForm::PastParticiple),
            _ => None,
        };

        Some(Self {
            pos,
            gender,
            number,
            person,
            mood,
            tense,
            non_finite,
        })
    }

    /// Convert the morphological information into dictionary metadata.
    pub fn to_metadata(&self) -> DictWordMetadata {
        let mut metadata = DictWordMetadata {
            pos_tag: self.pos,
            gender: self.gender,
            grammatical_number: self.number,
            ..Default::default()
        };

        match self.pos {
            Some(UPOS::ADJ) => metadata.adjective = Some(AdjectiveData::default()),
            Some(UPOS::ADP) => metadata.preposition = true,
            Some(UPOS::ADV) => metadata.adverb = Some(Default::default()),
            Some(UPOS::AUX) | Some(UPOS::VERB) => {
                metadata.verb = Some(VerbData {
                    is_auxiliary: Some(self.pos == Some(UPOS::AUX)),
                    spanish: Some(SpanishVerbData {
                        non_finite: self.non_finite,
                        mood: self.mood,
                        tense: self.tense,
                        person: self.person,
                        number: self.number,
                    }),
                    ..Default::default()
                });
            }
            Some(UPOS::CCONJ) | Some(UPOS::SCONJ) => {
                metadata.conjunction = Some(ConjunctionData::default())
            }
            Some(UPOS::DET) => metadata.determiner = Some(DeterminerData::default()),
            Some(UPOS::NOUN) => metadata.noun = Some(NounData::default()),
            Some(UPOS::PRON) => metadata.pronoun = Some(PronounData::default()),
            Some(UPOS::PROPN) => {
                metadata.noun = Some(NounData {
                    is_proper: Some(true),
                    ..Default::default()
                })
            }
            _ => {}
        }

        metadata
    }
}

/// Analyze a sentence with esMorph, returning one optional analysis per token.
pub fn analyze_sentence(words: &[String]) -> Option<Vec<Option<MorphInfo>>> {
    let dictionary = DICTIONARY.as_ref()?;
    let analyses = dictionary.analyze_sentence(words).ok()?;

    Some(
        analyses
            .iter()
            .map(|analyses| {
                analyses
                    .first()
                    .and_then(|analysis| MorphInfo::from_analysis(dictionary, analysis))
            })
            .collect(),
    )
}

/// Mark maximal nominal runs that contain a noun, proper noun, or pronoun head.
pub fn nominal_flags(analyses: &[Option<MorphInfo>]) -> Vec<bool> {
    let mut flags = vec![false; analyses.len()];
    let is_nominal = |info: &Option<MorphInfo>| {
        info.as_ref().and_then(|info| info.pos).is_some_and(|pos| {
            matches!(
                pos,
                UPOS::NOUN | UPOS::PROPN | UPOS::PRON | UPOS::ADJ | UPOS::DET | UPOS::NUM
            )
        })
    };
    let is_head = |info: &Option<MorphInfo>| {
        info.as_ref()
            .and_then(|info| info.pos)
            .is_some_and(|pos| matches!(pos, UPOS::NOUN | UPOS::PROPN | UPOS::PRON))
    };

    let mut start = 0;
    while start < analyses.len() {
        if !is_nominal(&analyses[start]) {
            start += 1;
            continue;
        }

        let mut end = start;
        let mut has_head = false;
        while end < analyses.len() && is_nominal(&analyses[end]) {
            has_head |= is_head(&analyses[end]);
            end += 1;
        }

        if has_head {
            flags[start..end].fill(true);
        }
        start = end;
    }

    flags
}
