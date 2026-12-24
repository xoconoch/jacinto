use crate::pos::brill::UPOS;
use crate::spell::{FstDictionary, MorphAnalysis};

use crate::{
    AdjectiveData, ConjunctionData, DeterminerData, DictWordMetadata, Gender, GrammaticalNumber,
    Mood, NonFiniteVerbForm, NounData, Person, PronounData, SpanishVerbData, Tense, VerbData,
};

/// Morphological information for one token, derived from the curated analyses.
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

impl From<MorphAnalysis> for MorphInfo {
    fn from(analysis: MorphAnalysis) -> Self {
        Self {
            pos: analysis.pos,
            gender: analysis.gender,
            number: analysis.number,
            person: analysis.person,
            mood: analysis.mood,
            tense: analysis.tense,
            non_finite: analysis.non_finite,
        }
    }
}

impl MorphInfo {
    fn proper_noun() -> Self {
        Self {
            pos: Some(UPOS::PROPN),
            ..Default::default()
        }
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

fn is_capitalized_word(text: &str) -> bool {
    text.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(|c| c.is_uppercase())
        && text.chars().any(|c| c.is_lowercase())
}

fn remove_accents_and_lower(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            _ => c,
        })
        .collect()
}

fn pick(candidates: &[MorphAnalysis], pos: UPOS) -> Option<MorphInfo> {
    candidates
        .iter()
        .copied()
        .find(|analysis| analysis.pos == Some(pos))
        .map(MorphInfo::from)
}

fn is_hyphen_token(text: &str) -> bool {
    matches!(text, "-" | "--" | "—" | "–")
}

/// Analyze a sentence with the curated analyses, returning one optional analysis per token.
pub fn analyze_sentence(words: &[String]) -> Option<Vec<Option<MorphInfo>>> {
    let dictionary = FstDictionary::curated();
    let candidates: Vec<Vec<MorphAnalysis>> = words
        .iter()
        .map(|word| {
            dictionary
                .word_analyses(word)
                .map(<[MorphAnalysis]>::to_vec)
                .unwrap_or_default()
        })
        .collect();

    let mut selected: Vec<Option<MorphInfo>> = candidates
        .iter()
        .map(|list| list.first().copied().map(MorphInfo::from))
        .collect();

    let opening = words
        .iter()
        .position(|word| word.chars().any(char::is_alphanumeric));

    // A capitalized word away from the sentence opening is a name. This
    // mirrors the tagger rule that overrides a common lower-case reading.
    for (index, word) in words.iter().enumerate() {
        if Some(index) != opening && is_capitalized_word(word) {
            selected[index] = Some(MorphInfo::proper_noun());
        }
    }

    // Resolve the most common ambiguous readings using local context.
    for index in 0..words.len() {
        if Some(index) == opening && is_capitalized_word(&words[index]) {
            continue;
        }
        if selected[index]
            .as_ref()
            .is_some_and(|info| info.pos == Some(UPOS::PROPN))
        {
            continue;
        }
        let list = &candidates[index];
        if list.is_empty() {
            continue;
        }

        let next_pos = selected
            .get(index + 1)
            .and_then(|v| v.as_ref())
            .and_then(|v| v.pos);
        let prev_pos = index
            .checked_sub(1)
            .and_then(|i| selected.get(i))
            .and_then(|v| v.as_ref())
            .and_then(|v| v.pos);
        let next_word = words.get(index + 1).map(|w| remove_accents_and_lower(w));
        let next2_pos = selected
            .get(index + 2)
            .and_then(|v| v.as_ref())
            .and_then(|v| v.pos);

        if list.iter().any(|a| a.pos == Some(UPOS::DET))
            && matches!(
                next_pos,
                Some(UPOS::NOUN | UPOS::ADJ | UPOS::PROPN | UPOS::DET)
            )
            && let Some(info) = pick(list, UPOS::DET)
        {
            selected[index] = Some(info);
            continue;
        }

        if list.iter().any(|a| a.pos == Some(UPOS::VERB))
            && matches!(
                next_pos,
                Some(UPOS::DET | UPOS::PRON | UPOS::PROPN | UPOS::NOUN)
            )
            && !(next_word.as_deref() == Some("a") && matches!(prev_pos, Some(UPOS::ADV)))
            && let Some(info) = pick(list, UPOS::VERB)
        {
            selected[index] = Some(info);
            continue;
        }

        if list.iter().any(|a| a.pos == Some(UPOS::ADJ))
            && next_word.as_deref().is_some_and(is_hyphen_token)
            && next2_pos == Some(UPOS::ADJ)
            && let Some(info) = pick(list, UPOS::ADJ)
        {
            selected[index] = Some(info);
            continue;
        }

        let has_participle = list.iter().any(|a| {
            a.pos == Some(UPOS::VERB) && a.non_finite == Some(NonFiniteVerbForm::PastParticiple)
        });
        if list.iter().any(|a| a.pos == Some(UPOS::ADJ))
            && prev_pos == Some(UPOS::AUX)
            && has_participle
            && let Some(info) = pick(list, UPOS::ADJ)
        {
            selected[index] = Some(info);
            continue;
        }

        if list.iter().any(|a| a.pos == Some(UPOS::NOUN))
            && matches!(prev_pos, Some(UPOS::DET | UPOS::ADJ))
            && selected[index].as_ref().and_then(|info| info.pos) != Some(UPOS::NOUN)
        {
            let prev_info = index
                .checked_sub(1)
                .and_then(|i| selected.get(i))
                .and_then(|v| v.as_ref());
            if let Some(info) = list
                .iter()
                .copied()
                .find(|candidate| {
                    candidate.pos == Some(UPOS::NOUN)
                        && prev_info.is_none_or(|previous| {
                            (previous.gender.is_none()
                                || candidate.gender.is_none()
                                || previous.gender == candidate.gender)
                                && (previous.number.is_none()
                                    || candidate.number.is_none()
                                    || previous.number == candidate.number)
                        })
                })
                .map(MorphInfo::from)
            {
                selected[index] = Some(info);
                continue;
            }
        }
    }

    Some(selected)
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
