mod flat_config;
mod structured_config;

use std::collections::BTreeMap;
use std::hash::BuildHasher;
use std::num::NonZero;
use std::sync::Arc;

use foldhash::quality::RandomState;
use hashbrown::HashMap;
use lru::LruCache;

use super::dashes::Dashes;
use super::ellipsis_length::EllipsisLength;
use super::expr_linter::run_on_chunk;
use super::long_sentences::LongSentences;
use super::no_french_spaces::NoFrenchSpaces;
use super::numeric_range_en_dash::NumericRangeEnDash;
use super::quote_spacing::QuoteSpacing;
use super::repeated_words::RepeatedWords;
use super::sentence_capitalization::SentenceCapitalization;
use super::spaces::Spaces;
use super::spanish::{
    SpanishAbbreviation, SpanishAbbreviationSpacing, SpanishAbriaHabria, SpanishAcronymCase,
    SpanishAdjectiveAgreement, SpanishAhiHay, SpanishAngleQuoteSpacing, SpanishAnglicisms,
    SpanishApocope, SpanishAppositiveAgreement, SpanishAunNo, SpanishCliticDuplication,
    SpanishCliticOrder, SpanishCliticPlacement, SpanishClosingMarks, SpanishCommonAccents,
    SpanishComplexListSemicolon, SpanishCompoundWords, SpanishConditionalProtasis, SpanishConque,
    SpanishContractions, SpanishDeTilde, SpanishDecimalComma, SpanishDemonymCase, SpanishDequeismo,
    SpanishDeterminerAgreement, SpanishDialogueDash, SpanishEchoHecho, SpanishElAccent,
    SpanishElAgua, SpanishEllipsisQuoteSpacing, SpanishEllipsisSpacing, SpanishEnumerationComma,
    SpanishFeminineExceptions, SpanishGenderSuffix, SpanishGerundMisuse, SpanishGustarAgreement,
    SpanishHaParticiple, SpanishHabemos, SpanishHaberImpersonal, SpanishHaberSi,
    SpanishHabianImpersonal, SpanishHanHabido, SpanishHayAhi, SpanishHayaHallaAlla,
    SpanishHubieron, SpanishImperativeClitics, SpanishImpersonalSeAgreement, SpanishInclusiveStyle,
    SpanishIndirectInterrogatives, SpanishInterrogativeAccents, SpanishIrregularForms,
    SpanishLaGente, SpanishLaismoLoismo, SpanishLanguageCase, SpanishLeismo, SpanishLightVerb,
    SpanishLongNounChain, SpanishMasTilde, SpanishMasculineExceptions, SpanishMenteStacking,
    SpanishMiAccent, SpanishMisplacedSpaces, SpanishMonthDayCase, SpanishMuletillas,
    SpanishNominalRegime, SpanishOpeningMarks, SpanishOrdinalMarks, SpanishParticipleAgreement,
    SpanishPlacePrepositions, SpanishPorPara, SpanishPorQueFamily,
    SpanishPredicateAdjectiveAgreement, SpanishPrefixHyphen, SpanishPrepositionRegime,
    SpanishPrepositionalLocutions, SpanishPreteriteEndings, SpanishPronounOrder,
    SpanishQuantifierAgreement, SpanishQueismo, SpanishQuoteHierarchy, SpanishQuoteStyle,
    SpanishRedundancy, SpanishRegimeQueismo, SpanishRelativeQuienAccent, SpanishSeQue,
    SpanishSeasonCase, SpanishSerEstar, SpanishSiMismo, SpanishSiTilde, SpanishSinoSiNo,
    SpanishStressAccent, SpanishSubjectVerbAgreement, SpanishSubjunctiveMood, SpanishTeTilde,
    SpanishTitleCase, SpanishTuAccent, SpanishTuboTuvo, SpanishUnitSpacing, SpanishVayaVallaBaya,
    SpanishVerbPeriphrasis, SpanishVocativeComma, SpanishVoseo, SpanishWordiness,
};
use super::spell_check::SpellCheck;
use super::unclosed_quotes::UnclosedQuotes;
use super::wordpress_dotcom::WordPressDotcom;
use super::{ExprLinter, HtmlDescriptionLinter, Lint, Linter};
use crate::linting::expr_linter::{Chunk, Sentence};
use crate::spell::Dictionary;
use crate::{Dialect, Document, Language, Lrc, TokenStringExt};

pub use flat_config::FlatConfig;
pub use structured_config::{
    HumanReadableSetting, HumanReadableStructuredConfig, StructuredConfig,
};

/// A struct for collecting the output of a number of individual [Linter]s.
/// Each child can be toggled via the public, mutable `Self::config` object.
pub struct LintGroup {
    pub config: FlatConfig,
    /// We use a binary map here so the ordering is stable.
    linters: BTreeMap<String, Box<dyn Linter>>,
    /// We use a binary map here so the ordering is stable.
    chunk_expr_linters: BTreeMap<String, Box<dyn ExprLinter<Unit = Chunk>>>,
    /// We use a binary map here so the ordering is stable.
    sentence_expr_linters: BTreeMap<String, Box<dyn ExprLinter<Unit = Sentence>>>,
    /// Since [`ExprLinter`]s operate on a chunk-basis, we can store a
    /// mapping of `Chunk -> Lint` and only rerun the expr linters
    /// when a chunk changes.
    ///
    /// Since the expr linter results also depend on the config, we hash it and pass it as part
    /// of the key.
    #[expect(clippy::complexity)]
    chunk_expr_cache: LruCache<(u64, u64), Lrc<BTreeMap<String, Vec<Lint>>>>,
    #[expect(clippy::complexity)]
    sentence_expr_cache: LruCache<(u64, u64), Lrc<BTreeMap<String, Vec<Lint>>>>,
    hasher_builder: RandomState,
    clashing_linter_names: Option<Vec<String>>,
}

impl LintGroup {
    // Constructor methods

    pub fn empty() -> Self {
        Self {
            config: FlatConfig::default(),
            linters: BTreeMap::new(),
            chunk_expr_linters: BTreeMap::new(),
            sentence_expr_linters: BTreeMap::new(),
            chunk_expr_cache: LruCache::new(NonZero::new(1000).unwrap()),
            sentence_expr_cache: LruCache::new(NonZero::new(1000).unwrap()),
            hasher_builder: RandomState::default(),
            clashing_linter_names: None,
        }
    }

    /// Check if the group already contains a linter with a given name.
    pub fn contains_key(&self, name: impl AsRef<str>) -> bool {
        self.linters.contains_key(name.as_ref())
            || self.chunk_expr_linters.contains_key(name.as_ref())
            || self.sentence_expr_linters.contains_key(name.as_ref())
    }

    /// Add a [`Linter`] to the group, returning whether the operation was successful.
    /// If it returns `false`, it is because a linter with that key already existed in the group.
    pub fn add(&mut self, name: impl AsRef<str>, linter: impl Linter + 'static) -> bool {
        if self.contains_key(&name) {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![name.as_ref().to_string()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(name.as_ref().to_string());
            }
            false
        } else {
            self.linters
                .insert(name.as_ref().to_string(), Box::new(linter));
            true
        }
    }

    /// Add a chunk-based [`ExprLinter`] to the group, returning whether the operation was successful.
    /// If it returns `false`, it is because a linter with that key already existed in the group.
    ///
    /// This function is not significantly different from [`Self::add`], but allows us to take
    /// advantage of some properties of chunk-based [`ExprLinter`]s for cache optimization.
    pub fn add_chunk_expr_linter(
        &mut self,
        name: impl AsRef<str>,
        linter: impl ExprLinter<Unit = Chunk> + 'static,
    ) -> bool {
        if self.contains_key(&name) {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![name.as_ref().to_string()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(name.as_ref().to_string());
            }
            false
        } else {
            self.chunk_expr_linters
                .insert(name.as_ref().to_string(), Box::new(linter) as _);
            true
        }
    }

    /// Add a sentence-based [`ExprLinter`] to the group, returning whether the operation was successful.
    /// If it returns `false`, it is because a linter with that key already existed in the group.
    pub fn add_sentence_expr_linter(
        &mut self,
        name: impl AsRef<str>,
        linter: impl ExprLinter<Unit = Sentence> + 'static,
    ) -> bool {
        if self.contains_key(&name) {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![name.as_ref().to_string()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(name.as_ref().to_string());
            }
            false
        } else {
            self.sentence_expr_linters
                .insert(name.as_ref().to_string(), Box::new(linter) as _);
            true
        }
    }

    /// Merge the contents of another [`LintGroup`] into this one.
    pub fn merge_from(&mut self, other: LintGroup) {
        self.config.merge_from(other.config);

        if let Some((conflicting_key, _)) = other.linters.iter().find(|(k, _)| self.contains_key(k))
        {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![conflicting_key.clone()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(conflicting_key.clone());
            }
        }
        self.linters.extend(other.linters);

        if let Some((conflicting_key, _)) = other
            .chunk_expr_linters
            .iter()
            .find(|(k, _)| self.contains_key(k))
        {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![conflicting_key.clone()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(conflicting_key.clone());
            }
        }
        self.chunk_expr_linters.extend(other.chunk_expr_linters);

        if let Some((conflicting_key, _)) = other
            .sentence_expr_linters
            .iter()
            .find(|(k, _)| self.contains_key(k))
        {
            if self.clashing_linter_names.is_none() {
                self.clashing_linter_names = Some(vec![conflicting_key.clone()]);
            } else if let Some(clashing_names) = &mut self.clashing_linter_names {
                clashing_names.push(conflicting_key.clone());
            }
        }
        self.sentence_expr_linters
            .extend(other.sentence_expr_linters);
    }

    pub fn iter_keys(&self) -> impl Iterator<Item = &str> {
        self.linters
            .keys()
            .chain(self.chunk_expr_linters.keys())
            .chain(self.sentence_expr_linters.keys())
            .map(|v| v.as_str())
    }

    /// Set all contained rules to a specific value.
    /// Passing `None` will unset that rule, allowing it to assume its default state.
    pub fn set_all_rules_to(&mut self, enabled: Option<bool>) {
        let keys = self.iter_keys().map(|v| v.to_string()).collect::<Vec<_>>();

        for key in keys {
            match enabled {
                Some(v) => self.config.set_rule_enabled(key, v),
                None => self.config.unset_rule_enabled(key),
            }
        }
    }

    /// Get map from each contained linter's name to its associated description.
    pub fn all_descriptions(&self) -> HashMap<&str, &str> {
        self.linters
            .iter()
            .map(|(key, value)| (key.as_str(), value.description()))
            .chain(
                self.chunk_expr_linters
                    .iter()
                    .map(|(key, value)| (key.as_str(), ExprLinter::description(value))),
            )
            .chain(
                self.sentence_expr_linters
                    .iter()
                    .map(|(key, value)| (key.as_str(), ExprLinter::description(value))),
            )
            .collect()
    }

    /// Get map from each contained linter's name to its associated description, rendered to HTML.
    pub fn all_descriptions_html(&self) -> HashMap<&str, String> {
        self.linters
            .iter()
            .map(|(key, value)| (key.as_str(), value.description_html()))
            .chain(
                self.chunk_expr_linters
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.description_html())),
            )
            .chain(
                self.sentence_expr_linters
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.description_html())),
            )
            .collect()
    }

    /// Swap out [`Self::config`] with another [`FlatConfig`].
    pub fn with_lint_config(mut self, config: FlatConfig) -> Self {
        self.config.merge_from(config);
        self
    }

    /// Set the word count above which the `LongSentences` rule warns.
    pub fn with_max_sentence_words(mut self, max_words: usize) -> Self {
        self.set_max_sentence_words(max_words);
        self
    }

    /// Set the word count above which the `LongSentences` rule warns.
    pub fn set_max_sentence_words(&mut self, max_words: usize) {
        self.linters.insert(
            "LongSentences".to_owned(),
            Box::new(LongSentences::new(max_words)),
        );
    }

    pub fn new_curated(dictionary: Arc<impl Dictionary + 'static>, dialect: Dialect) -> Self {
        let mut out = Self::empty();

        out.add("Dashes", Dashes::default());
        out.add("EllipsisLength", EllipsisLength);
        out.add("LongSentences", LongSentences::default());
        out.add("NoFrenchSpaces", NoFrenchSpaces);
        out.add("QuoteSpacing", QuoteSpacing::default());
        out.add("RepeatedWords", RepeatedWords::default());
        out.add("Spaces", Spaces);
        out.add("UnclosedQuotes", UnclosedQuotes);
        out.add("WordPressDotcom", WordPressDotcom);
        out.add(
            "SentenceCapitalization",
            SentenceCapitalization::new(dictionary.clone()),
        );
        out.add_chunk_expr_linter("NumericRangeEnDash", NumericRangeEnDash::default());
        out.add("SpellCheck", SpellCheck::new(dictionary.clone(), dialect));

        if dialect.language() == Language::Spanish {
            out.add("SpanishAdjectiveAgreement", SpanishAdjectiveAgreement);
            out.add("SpanishApocope", SpanishApocope);
            out.add("SpanishAppositiveAgreement", SpanishAppositiveAgreement);
            out.add_chunk_expr_linter("SpanishAunNo", SpanishAunNo::default());
            out.add_chunk_expr_linter("SpanishCliticOrder", SpanishCliticOrder::default());
            out.add("SpanishClosingMarks", SpanishClosingMarks);
            out.add("SpanishEllipsisSpacing", SpanishEllipsisSpacing);
            out.add("SpanishEnumerationComma", SpanishEnumerationComma);
            out.add("SpanishAbriaHabria", SpanishAbriaHabria);
            out.add_chunk_expr_linter("SpanishAnglicisms", SpanishAnglicisms::default());
            out.add("SpanishAhiHay", SpanishAhiHay);
            out.add("SpanishCliticDuplication", SpanishCliticDuplication);
            out.add("SpanishCliticPlacement", SpanishCliticPlacement);
            out.add("SpanishCommonAccents", SpanishCommonAccents);
            out.add("SpanishConditionalProtasis", SpanishConditionalProtasis);
            out.add("SpanishConque", SpanishConque);
            out.add("SpanishDecimalComma", SpanishDecimalComma);
            out.add("SpanishLaismoLoismo", SpanishLaismoLoismo);
            out.add_chunk_expr_linter("SpanishLightVerb", SpanishLightVerb::default());
            out.add("SpanishLongNounChain", SpanishLongNounChain);
            out.add("SpanishMenteStacking", SpanishMenteStacking);
            out.add("SpanishLeismo", SpanishLeismo::new(dialect));
            out.add("SpanishVoseo", SpanishVoseo::new(dialect));
            out.add("SpanishGenderSuffix", SpanishGenderSuffix);
            out.add("SpanishGerundMisuse", SpanishGerundMisuse);
            out.add("SpanishStressAccent", SpanishStressAccent);
            out.add("SpanishSubjunctiveMood", SpanishSubjunctiveMood);
            out.add_chunk_expr_linter("SpanishContractions", SpanishContractions::default());
            out.add("SpanishCompoundWords", SpanishCompoundWords);
            out.add("SpanishDeTilde", SpanishDeTilde);
            out.add_chunk_expr_linter("SpanishDequeismo", SpanishDequeismo::default());
            out.add_chunk_expr_linter(
                "SpanishDeterminerAgreement",
                SpanishDeterminerAgreement::default(),
            );
            out.add_chunk_expr_linter("SpanishEchoHecho", SpanishEchoHecho::default());
            out.add_chunk_expr_linter("SpanishElAccent", SpanishElAccent::default());
            out.add_chunk_expr_linter("SpanishElAgua", SpanishElAgua::default());
            out.add_chunk_expr_linter(
                "SpanishFeminineExceptions",
                SpanishFeminineExceptions::default(),
            );
            out.add_chunk_expr_linter("SpanishHaParticiple", SpanishHaParticiple::default());
            out.add_chunk_expr_linter("SpanishHanHabido", SpanishHanHabido::default());
            out.add_chunk_expr_linter("SpanishHayAhi", SpanishHayAhi::default());
            out.add("SpanishHaberImpersonal", SpanishHaberImpersonal);
            out.add("SpanishHayaHallaAlla", SpanishHayaHallaAlla);
            out.add_chunk_expr_linter("SpanishHaberSi", SpanishHaberSi::default());
            out.add_chunk_expr_linter("SpanishHabemos", SpanishHabemos::default());
            out.add_chunk_expr_linter(
                "SpanishHabianImpersonal",
                SpanishHabianImpersonal::default(),
            );
            out.add("SpanishGustarAgreement", SpanishGustarAgreement);
            out.add_chunk_expr_linter("SpanishInclusiveStyle", SpanishInclusiveStyle::default());
            out.add("SpanishImperativeClitics", SpanishImperativeClitics);
            out.add("SpanishImpersonalSeAgreement", SpanishImpersonalSeAgreement);
            out.add_chunk_expr_linter("SpanishHubieron", SpanishHubieron::default());
            out.add_chunk_expr_linter(
                "SpanishIndirectInterrogatives",
                SpanishIndirectInterrogatives::default(),
            );
            out.add_chunk_expr_linter(
                "SpanishInterrogativeAccents",
                SpanishInterrogativeAccents::default(),
            );
            out.add("SpanishIrregularForms", SpanishIrregularForms);
            out.add_chunk_expr_linter(
                "SpanishMasculineExceptions",
                SpanishMasculineExceptions::default(),
            );
            out.add_chunk_expr_linter("SpanishMiAccent", SpanishMiAccent::default());
            out.add(
                "SpanishMisplacedSpaces",
                SpanishMisplacedSpaces::new(dictionary.clone()),
            );
            out.add("SpanishMuletillas", SpanishMuletillas);
            out.add("SpanishLaGente", SpanishLaGente::default());
            out.add("SpanishMasTilde", SpanishMasTilde);
            out.add("SpanishLanguageCase", SpanishLanguageCase);
            out.add("SpanishMonthDayCase", SpanishMonthDayCase);
            out.add("SpanishDemonymCase", SpanishDemonymCase);
            out.add("SpanishSeasonCase", SpanishSeasonCase);
            out.add("SpanishTitleCase", SpanishTitleCase);
            out.add("SpanishAcronymCase", SpanishAcronymCase);
            out.add("SpanishAbbreviation", SpanishAbbreviation);
            out.add("SpanishAbbreviationSpacing", SpanishAbbreviationSpacing);
            out.add("SpanishUnitSpacing", SpanishUnitSpacing);
            out.add("SpanishPrefixHyphen", SpanishPrefixHyphen);
            out.add("SpanishQuoteHierarchy", SpanishQuoteHierarchy);
            out.add("SpanishAngleQuoteSpacing", SpanishAngleQuoteSpacing);
            out.add("SpanishEllipsisQuoteSpacing", SpanishEllipsisQuoteSpacing);
            out.add("SpanishDialogueDash", SpanishDialogueDash);
            out.add("SpanishComplexListSemicolon", SpanishComplexListSemicolon);
            out.add("SpanishQuoteStyle", SpanishQuoteStyle::new(dialect));
            out.add_chunk_expr_linter("SpanishNominalRegime", SpanishNominalRegime::default());
            out.add("SpanishOpeningMarks", SpanishOpeningMarks);
            out.add("SpanishOrdinalMarks", SpanishOrdinalMarks);
            out.add("SpanishParticipleAgreement", SpanishParticipleAgreement);
            out.add("SpanishPlacePrepositions", SpanishPlacePrepositions);
            out.add_chunk_expr_linter("SpanishPorPara", SpanishPorPara::default());
            out.add(
                "SpanishPrepositionalLocutions",
                SpanishPrepositionalLocutions,
            );
            out.add("SpanishPreteriteEndings", SpanishPreteriteEndings);
            out.add(
                "SpanishPredicateAdjectiveAgreement",
                SpanishPredicateAdjectiveAgreement,
            );
            out.add("SpanishPorQueFamily", SpanishPorQueFamily);
            out.add("SpanishRelativeQuienAccent", SpanishRelativeQuienAccent);
            out.add_chunk_expr_linter(
                "SpanishPrepositionRegime",
                SpanishPrepositionRegime::default(),
            );
            out.add_chunk_expr_linter("SpanishPronounOrder", SpanishPronounOrder::default());
            out.add(
                "SpanishQuantifierAgreement",
                SpanishQuantifierAgreement::default(),
            );
            out.add_chunk_expr_linter("SpanishQueismo", SpanishQueismo::default());
            out.add_chunk_expr_linter("SpanishRegimeQueismo", SpanishRegimeQueismo::default());
            out.add_chunk_expr_linter("SpanishRedundancy", SpanishRedundancy::default());
            out.add("SpanishSeQue", SpanishSeQue);
            out.add("SpanishSerEstar", SpanishSerEstar);
            out.add("SpanishTuboTuvo", SpanishTuboTuvo);
            out.add("SpanishSiTilde", SpanishSiTilde);
            out.add_chunk_expr_linter("SpanishSiMismo", SpanishSiMismo::default());
            out.add("SpanishSubjectVerbAgreement", SpanishSubjectVerbAgreement);
            out.add("SpanishVayaVallaBaya", SpanishVayaVallaBaya);
            out.add_chunk_expr_linter("SpanishWordiness", SpanishWordiness::default());
            out.add("SpanishVerbPeriphrasis", SpanishVerbPeriphrasis);
            out.add("SpanishVocativeComma", SpanishVocativeComma);
            out.add_chunk_expr_linter("SpanishSinoSiNo", SpanishSinoSiNo::default());
            out.add_chunk_expr_linter("SpanishTeTilde", SpanishTeTilde::default());
            out.add_chunk_expr_linter("SpanishTuAccent", SpanishTuAccent::default());
        }

        let mut out = out.with_lint_config(StructuredConfig::curated().to_flat_config().unwrap());

        for name in [
            "Dashes",
            "EllipsisLength",
            "LongSentences",
            "NoFrenchSpaces",
            "QuoteSpacing",
            "RepeatedWords",
            "Spaces",
            "UnclosedQuotes",
            "WordPressDotcom",
            "SentenceCapitalization",
            "NumericRangeEnDash",
            "SpellCheck",
        ] {
            out.config.set_rule_enabled_if_unset(name, true);
        }

        if dialect.language() == Language::Spanish {
            for name in [
                "SpanishAbriaHabria",
                "SpanishAnglicisms",
                "SpanishAdjectiveAgreement",
                "SpanishAhiHay",
                "SpanishApocope",
                "SpanishAppositiveAgreement",
                "SpanishAunNo",
                "SpanishCliticDuplication",
                "SpanishCliticOrder",
                "SpanishCliticPlacement",
                "SpanishClosingMarks",
                "SpanishCommonAccents",
                "SpanishConditionalProtasis",
                "SpanishConque",
                "SpanishDecimalComma",
                "SpanishLaismoLoismo",
                "SpanishLightVerb",
                "SpanishLongNounChain",
                "SpanishMenteStacking",
                "SpanishLeismo",
                "SpanishVoseo",
                "SpanishGenderSuffix",
                "SpanishGerundMisuse",
                "SpanishStressAccent",
                "SpanishSubjunctiveMood",
                "SpanishContractions",
                "SpanishCompoundWords",
                "SpanishDeTilde",
                "SpanishDequeismo",
                "SpanishDeterminerAgreement",
                "SpanishEchoHecho",
                "SpanishElAccent",
                "SpanishElAgua",
                "SpanishEllipsisSpacing",
                "SpanishEnumerationComma",
                "SpanishFeminineExceptions",
                "SpanishHaParticiple",
                "SpanishHaberImpersonal",
                "SpanishHayaHallaAlla",
                "SpanishHaberSi",
                "SpanishHanHabido",
                "SpanishHayAhi",
                "SpanishHabemos",
                "SpanishHabianImpersonal",
                "SpanishHubieron",
                "SpanishImperativeClitics",
                "SpanishImpersonalSeAgreement",
                "SpanishIndirectInterrogatives",
                "SpanishInterrogativeAccents",
                "SpanishMasTilde",
                "SpanishMasculineExceptions",
                "SpanishLanguageCase",
                "SpanishMiAccent",
                "SpanishMisplacedSpaces",
                "SpanishMonthDayCase",
                "SpanishMuletillas",
                "SpanishDemonymCase",
                "SpanishSeasonCase",
                "SpanishTitleCase",
                "SpanishAcronymCase",
                "SpanishAbbreviation",
                "SpanishAbbreviationSpacing",
                "SpanishUnitSpacing",
                "SpanishPrefixHyphen",
                "SpanishQuoteHierarchy",
                "SpanishAngleQuoteSpacing",
                "SpanishEllipsisQuoteSpacing",
                "SpanishDialogueDash",
                "SpanishComplexListSemicolon",
                "SpanishNominalRegime",
                "SpanishOpeningMarks",
                "SpanishOrdinalMarks",
                "SpanishParticipleAgreement",
                "SpanishPlacePrepositions",
                "SpanishPorPara",
                "SpanishPrepositionalLocutions",
                "SpanishPreteriteEndings",
                "SpanishPorQueFamily",
                "SpanishPredicateAdjectiveAgreement",
                "SpanishPrepositionRegime",
                "SpanishPronounOrder",
                "SpanishQuantifierAgreement",
                "SpanishQueismo",
                "SpanishRedundancy",
                "SpanishRelativeQuienAccent",
                "SpanishRegimeQueismo",
                "SpanishSeQue",
                "SpanishSerEstar",
                "SpanishSiTilde",
                "SpanishSiMismo",
                "SpanishSinoSiNo",
                "SpanishSubjectVerbAgreement",
                "SpanishVayaVallaBaya",
                "SpanishWordiness",
                "SpanishVerbPeriphrasis",
                "SpanishVocativeComma",
                "SpanishTeTilde",
                "SpanishTuboTuvo",
                "SpanishTuAccent",
            ] {
                out.config.set_rule_enabled_if_unset(name, true);
            }
        }

        out
    }

    /// Create a new curated group with all config values cleared out.
    pub fn new_curated_empty_config(
        dictionary: Arc<impl Dictionary + 'static>,
        dialect: Dialect,
    ) -> Self {
        let mut group = Self::new_curated(dictionary, dialect);
        group.config.clear();
        group
    }

    pub fn organized_lints(&mut self, document: &Document) -> BTreeMap<String, Vec<Lint>> {
        let mut results = BTreeMap::new();

        // Normal linters
        for (key, linter) in &mut self.linters {
            if self.config.is_rule_enabled(key) {
                results.insert(key.to_owned(), linter.lint(document));
            }
        }

        // Expr linters
        for chunk in document.iter_chunks() {
            let Some(chunk_span) = chunk.span() else {
                continue;
            };

            let chunk_chars = document.get_span_content(&chunk_span);
            let config_hash = self.hasher_builder.hash_one(&self.config);
            let char_hash = self.hasher_builder.hash_one(chunk_chars);
            let cache_key = (char_hash, config_hash);

            let chunk_results = if let Some(hit) = self.chunk_expr_cache.get(&cache_key) {
                hit.clone()
            } else {
                let mut pattern_lints = BTreeMap::new();

                for (key, linter) in &mut self.chunk_expr_linters {
                    if self.config.is_rule_enabled(key) {
                        let lints =
                            run_on_chunk(linter, chunk, document.get_source()).map(|mut l| {
                                l.span.pull_by(chunk_span.start);
                                l
                            });

                        pattern_lints.insert(key.clone(), lints.collect());
                    }
                }

                let pattern_lints = Lrc::new(pattern_lints);

                self.chunk_expr_cache.put(cache_key, pattern_lints.clone());
                pattern_lints
            };

            for (key, vec) in chunk_results.iter() {
                results
                    .entry(key.to_owned())
                    .or_default()
                    .extend(vec.iter().cloned().map(|mut lint| {
                        // Bring the spans back into document-space
                        lint.span.push_by(chunk_span.start);
                        lint
                    }));
            }
        }

        // Sentence Expr linters
        for sentence in document.iter_sentences() {
            let Some(sentence_span) = sentence.span() else {
                continue;
            };

            let sentence_chars = document.get_span_content(&sentence_span);
            let config_hash = self.hasher_builder.hash_one(&self.config);
            let char_hash = self.hasher_builder.hash_one(sentence_chars);
            let cache_key = (char_hash, config_hash);

            let sentence_results = if let Some(hit) = self.sentence_expr_cache.get(&cache_key) {
                hit.clone()
            } else {
                let mut pattern_lints = BTreeMap::new();

                for (key, linter) in &mut self.sentence_expr_linters {
                    if self.config.is_rule_enabled(key) {
                        let lints =
                            run_on_chunk(linter, sentence, document.get_source()).map(|mut l| {
                                l.span.pull_by(sentence_span.start);
                                l
                            });

                        pattern_lints.insert(key.clone(), lints.collect());
                    }
                }

                let pattern_lints = Lrc::new(pattern_lints);

                self.sentence_expr_cache
                    .put(cache_key, pattern_lints.clone());
                pattern_lints
            };

            for (key, vec) in sentence_results.iter() {
                results
                    .entry(key.to_owned())
                    .or_default()
                    .extend(vec.iter().cloned().map(|mut lint| {
                        // Bring the spans back into document-space
                        lint.span.push_by(sentence_span.start);
                        lint
                    }));
            }
        }

        results
    }
}

impl Default for LintGroup {
    fn default() -> Self {
        Self::empty()
    }
}

impl Linter for LintGroup {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        self.organized_lints(document)
            .into_values()
            .flatten()
            .collect()
    }

    fn description(&self) -> &str {
        "A collection of linters that can be run as one."
    }
}

#[cfg(test)]
mod spanish_tests {
    use super::LintGroup;
    use crate::Dialect;
    use crate::linting::tests::assert_lint_count;
    use crate::spell::FstDictionary;

    fn group() -> LintGroup {
        LintGroup::new_curated(FstDictionary::curated(), Dialect::Spain)
    }

    #[test]
    fn lints_spanish_contraction() {
        assert_lint_count("Voy a el mercado.", group(), 1);
    }

    #[test]
    fn lints_dequeismo() {
        assert_lint_count("Pienso de que es tarde.", group(), 1);
    }

    #[test]
    fn lints_impersonal_habian() {
        assert_lint_count("Habían muchas personas.", group(), 1);
    }

    #[test]
    fn lints_article_gender_exception() {
        assert_lint_count("La libro es bueno.", group(), 1);
    }

    #[test]
    fn spanish_accent_rules_are_enabled() {
        let group = group();
        for name in [
            "SpanishCommonAccents",
            "SpanishStressAccent",
            "SpanishDeTilde",
            "SpanishSiTilde",
            "SpanishMasTilde",
            "SpanishPorQueFamily",
            "SpanishRelativeQuienAccent",
        ] {
            assert!(group.contains_key(name), "{name} is not registered");
            assert!(group.config.is_rule_enabled(name), "{name} is disabled");
        }
    }

    #[test]
    fn spanish_agreement_rules_are_enabled() {
        let group = group();
        for name in [
            "SpanishSubjectVerbAgreement",
            "SpanishPredicateAdjectiveAgreement",
            "SpanishParticipleAgreement",
            "SpanishImpersonalSeAgreement",
            "SpanishAppositiveAgreement",
            "SpanishApocope",
            "SpanishGenderSuffix",
        ] {
            assert!(group.contains_key(name), "{name} is not registered");
            assert!(group.config.is_rule_enabled(name), "{name} is disabled");
        }
    }

    #[test]
    fn lints_spanish_subject_verb_agreement() {
        assert_lint_count("Los niños juega.", group(), 1);
    }

    #[test]
    fn clean_agreement_sentence_has_no_lints() {
        assert_lint_count(
            "El niño de la casa juega mientras las niñas, cansadas, leen.",
            group(),
            0,
        );
    }

    #[test]
    fn spanish_verb_rules_are_enabled() {
        let group = group();
        for name in [
            "SpanishSubjunctiveMood",
            "SpanishConditionalProtasis",
            "SpanishVerbPeriphrasis",
            "SpanishGerundMisuse",
            "SpanishSerEstar",
            "SpanishCliticPlacement",
            "SpanishCliticDuplication",
            "SpanishPreteriteEndings",
            "SpanishImperativeClitics",
            "SpanishHaberImpersonal",
        ] {
            assert!(group.contains_key(name), "{name} is not registered");
            assert!(group.config.is_rule_enabled(name), "{name} is disabled");
        }
    }

    #[test]
    fn spanish_preposition_homophone_punctuation_rules_are_enabled() {
        let group = group();
        for name in [
            "SpanishNominalRegime",
            "SpanishPorPara",
            "SpanishPlacePrepositions",
            "SpanishPrepositionalLocutions",
            "SpanishRegimeQueismo",
            "SpanishHayaHallaAlla",
            "SpanishVayaVallaBaya",
            "SpanishTuboTuvo",
            "SpanishAbriaHabria",
            "SpanishConque",
            "SpanishAhiHay",
            "SpanishVocativeComma",
            "SpanishEnumerationComma",
            "SpanishOrdinalMarks",
            "SpanishDecimalComma",
            "SpanishEllipsisSpacing",
        ] {
            assert!(group.contains_key(name), "{name} is not registered");
            assert!(group.config.is_rule_enabled(name), "{name} is disabled");
        }
    }

    #[test]
    fn spanish_style_and_dialect_rules_are_enabled() {
        let group = group();
        for name in [
            "SpanishAnglicisms",
            "SpanishWordiness",
            "SpanishLightVerb",
            "SpanishMenteStacking",
            "SpanishLongNounChain",
            "SpanishVoseo",
            "SpanishLeismo",
            "SpanishLaismoLoismo",
            "SpanishDemonymCase",
            "SpanishSeasonCase",
            "SpanishTitleCase",
            "SpanishAcronymCase",
            "SpanishAbbreviation",
            "SpanishAbbreviationSpacing",
            "SpanishUnitSpacing",
            "SpanishPrefixHyphen",
            "SpanishQuoteHierarchy",
            "SpanishAngleQuoteSpacing",
            "SpanishEllipsisQuoteSpacing",
            "SpanishDialogueDash",
            "SpanishComplexListSemicolon",
        ] {
            assert!(group.contains_key(name), "{name} is not registered");
            assert!(group.config.is_rule_enabled(name), "{name} is disabled");
        }
        assert!(!group.config.is_rule_enabled("SpanishInclusiveStyle"));
        assert!(!group.config.is_rule_enabled("SpanishQuoteStyle"));
    }

    #[test]
    fn clean_spanish_has_no_lints() {
        assert_lint_count("Voy al mercado esta mañana.", group(), 0);
    }
}
