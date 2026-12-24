use std::{
    borrow::Cow,
    cell::RefCell,
    sync::{Arc, LazyLock, OnceLock},
};

use fst::{IntoStreamer, Map as FstMap, Streamer, map::StreamWithState};
use hashbrown::HashMap;
use levenshtein_automata::{DFA, LevenshteinAutomatonBuilder};

use super::{Dictionary, FuzzyMatchResult, MorphAnalysis, WordId, decode_word_entries};
use crate::{CharString, CharStringExt, DictWordMetadata};

/// An immutable dictionary allowing for very fast spellchecking.
///
/// For dictionaries with changing contents, such as user and file dictionaries, prefer
/// [`MutableDictionary`].
pub struct FstDictionary {
    /// Used for fuzzy-finding the index of words or metadata.
    word_map: FstMap<Vec<u8>>,
    /// Canonical spellings and metadata, indexed by the values in `word_map`.
    /// Sorted by the lowercase form used as the FST key.
    words: Vec<(CharString, DictWordMetadata)>,
    /// Morphological readings for each curated word, in priority order.
    analyses: Vec<Vec<MorphAnalysis>>,
    /// Lazily built reverse index for [`Dictionary::get_word_from_id`].
    id_index: OnceLock<HashMap<WordId, usize>>,
}

const EXPECTED_DISTANCE: u8 = 3;
const TRANSPOSITION_COST_ONE: bool = true;

static DICT: LazyLock<Arc<FstDictionary>> = LazyLock::new(|| {
    Arc::new(FstDictionary::precompiled(
        include_bytes!(concat!(env!("OUT_DIR"), "/spanish_words.bin.deflate")),
        include_bytes!(concat!(env!("OUT_DIR"), "/spanish_fst.bin.deflate")),
    ))
});

thread_local! {
    // Builders are computationally expensive and do not depend on the word, so we store a
    // collection of builders and the associated edit distance here.
    // Currently, the edit distance we use is three, but a value that does not exist in this
    // collection will create a new builder of that distance and push it to the collection.
    static AUTOMATON_BUILDERS: RefCell<Vec<(u8, LevenshteinAutomatonBuilder)>> = RefCell::new(vec![(
        EXPECTED_DISTANCE,
        LevenshteinAutomatonBuilder::new(EXPECTED_DISTANCE, TRANSPOSITION_COST_ONE),
    )]);
}

impl PartialEq for FstDictionary {
    fn eq(&self, other: &Self) -> bool {
        self.words == other.words
    }
}

impl FstDictionary {
    /// Create a dictionary from the curated dictionary included
    /// in the Jacinto binary.
    pub fn curated() -> Arc<Self> {
        (*DICT).clone()
    }

    /// Return the stored morphological readings for a curated word, in priority order.
    pub fn word_analyses(&self, word: &str) -> Option<&[MorphAnalysis]> {
        let key = word.to_lowercase().into_bytes();
        let index = self.word_map.get(key)?;
        self.analyses.get(index as usize).map(Vec::as_slice)
    }

    /// Create the curated dictionary from the compressed precompiled word and FST blobs.
    fn precompiled(word_bytes: &[u8], fst_bytes: &[u8]) -> Self {
        let (words, analyses) = decode_word_entries(&crate::decompress_bytes(word_bytes));
        let word_map = FstMap::new(crate::decompress_bytes(fst_bytes))
            .expect("Failed to load curated dictionary FST");
        Self {
            word_map,
            words,
            analyses,
            id_index: OnceLock::new(),
        }
    }

    /// Construct a new [`FstDictionary`] using a wordlist as a source.
    /// This can be expensive, so only use this if fast fuzzy searches are worth it.
    pub fn new(mut words: Vec<(CharString, DictWordMetadata)>) -> Self {
        words.sort_unstable_by_key(|(word, _)| word.to_lower().to_vec());
        words.dedup_by(|(a, _), (b, _)| a.to_lower() == b.to_lower());

        let mut builder = fst::MapBuilder::memory();
        for (index, (word, _)) in words.iter().enumerate() {
            let key: String = word.to_lower().iter().collect();
            builder
                .insert(key, index as u64)
                .expect("Insertion not in lexicographical order!");
        }

        let fst_bytes = builder.into_inner().unwrap();
        let word_map = FstMap::new(fst_bytes).expect("Unable to build FST map.");
        let word_count = words.len();

        FstDictionary {
            word_map,
            words,
            analyses: vec![Vec::new(); word_count],
            id_index: OnceLock::new(),
        }
    }

    fn key_for(word: &[char]) -> Vec<u8> {
        word.to_lower().iter().collect::<String>().into_bytes()
    }

    fn lookup(&self, word: &[char]) -> Option<&(CharString, DictWordMetadata)> {
        let key = Self::key_for(word);
        let index = self.word_map.get(key)?;
        self.words.get(index as usize)
    }

    fn lookup_str(&self, word: &str) -> Option<&(CharString, DictWordMetadata)> {
        let key = word.to_lowercase().into_bytes();
        let index = self.word_map.get(key)?;
        self.words.get(index as usize)
    }
}

fn build_dfa(max_distance: u8, query: &str) -> DFA {
    // Insert if it does not exist
    AUTOMATON_BUILDERS.with_borrow_mut(|v| {
        if !v.iter().any(|t| t.0 == max_distance) {
            v.push((
                max_distance,
                LevenshteinAutomatonBuilder::new(max_distance, TRANSPOSITION_COST_ONE),
            ));
        }
    });

    AUTOMATON_BUILDERS.with_borrow(|v| {
        v.iter()
            .find(|a| a.0 == max_distance)
            .unwrap()
            .1
            .build_dfa(query)
    })
}

/// Consumes a DFA stream and emits the index-edit distance pairs it produces.
fn stream_distances_vec(stream: &mut StreamWithState<&DFA>, dfa: &DFA) -> Vec<(u64, u8)> {
    let mut word_index_pairs = Vec::new();
    while let Some((_, v, s)) = stream.next() {
        word_index_pairs.push((v, dfa.distance(s).to_u8()));
    }

    word_index_pairs
}

/// Merges index-distance pairs, keeping the smallest distance for each word.
fn merge_best_distances(
    best_distances: &mut HashMap<u64, u8>,
    distances: impl IntoIterator<Item = (u64, u8)>,
) {
    for (idx, dist) in distances {
        best_distances
            .entry(idx)
            .and_modify(|existing| *existing = (*existing).min(dist))
            .or_insert(dist);
    }
}

impl Dictionary for FstDictionary {
    fn contains_word(&self, word: &[char]) -> bool {
        self.lookup(word).is_some()
    }

    fn contains_word_str(&self, word: &str) -> bool {
        self.lookup_str(word).is_some()
    }

    fn get_word_metadata(&self, word: &[char]) -> Option<Cow<'_, DictWordMetadata>> {
        self.lookup(word)
            .map(|(_, metadata)| Cow::Borrowed(metadata))
    }

    fn get_word_metadata_str(&self, word: &str) -> Option<Cow<'_, DictWordMetadata>> {
        self.lookup_str(word)
            .map(|(_, metadata)| Cow::Borrowed(metadata))
    }

    fn fuzzy_match(
        &'_ self,
        word: &[char],
        max_distance: u8,
        max_results: usize,
    ) -> Vec<FuzzyMatchResult<'_>> {
        let misspelled_word_charslice = word.normalized();
        let misspelled_word_string = misspelled_word_charslice.to_string();
        let misspelled_lower = misspelled_word_string.to_lowercase();
        let is_already_lower = misspelled_lower == misspelled_word_string;

        // Actual FST search
        let dfa = build_dfa(max_distance, &misspelled_word_string);
        let mut word_indexes_stream = self.word_map.search_with_state(&dfa).into_stream();
        let upper_dists = stream_distances_vec(&mut word_indexes_stream, &dfa);

        // Merge the two results, keeping the smallest distance when both DFAs match.
        // The uppercase and lowercase searches can return different result counts, so
        // we can't simply zip the vectors without losing matches.
        let mut best_distances = HashMap::<u64, u8>::new();

        merge_best_distances(&mut best_distances, upper_dists);

        // Only build the lowercase DFA when the query is not already lowercase.
        if !is_already_lower {
            let dfa_lowercase = build_dfa(max_distance, &misspelled_lower);
            let mut word_indexes_lowercase_stream = self
                .word_map
                .search_with_state(&dfa_lowercase)
                .into_stream();
            let lower_dists =
                stream_distances_vec(&mut word_indexes_lowercase_stream, &dfa_lowercase);

            merge_best_distances(&mut best_distances, lower_dists);
        }

        let mut merged = Vec::with_capacity(best_distances.len());
        for (index, edit_distance) in best_distances {
            let (word, metadata) = &self.words[index as usize];
            merged.push(FuzzyMatchResult {
                word,
                edit_distance,
                metadata: Cow::Borrowed(metadata),
            });
        }

        // Ignore exact matches
        merged.retain(|v| v.edit_distance > 0);
        merged.sort_unstable_by(|a, b| {
            a.edit_distance
                .cmp(&b.edit_distance)
                .then_with(|| a.word.cmp(b.word))
        });
        merged.truncate(max_results);

        merged
    }

    fn fuzzy_match_str(
        &'_ self,
        word: &str,
        max_distance: u8,
        max_results: usize,
    ) -> Vec<FuzzyMatchResult<'_>> {
        self.fuzzy_match(
            word.chars().collect::<Vec<_>>().as_slice(),
            max_distance,
            max_results,
        )
    }

    fn words_iter(&self) -> Box<dyn Iterator<Item = &'_ [char]> + Send + '_> {
        Box::new(self.words.iter().map(|(word, _)| word.as_slice()))
    }

    fn word_count(&self) -> usize {
        self.words.len()
    }

    fn contains_exact_word(&self, word: &[char]) -> bool {
        let normalized = word.normalized();
        self.lookup(normalized.as_ref())
            .is_some_and(|(canonical, _)| canonical.as_slice() == normalized.as_ref())
    }

    fn contains_exact_word_str(&self, word: &str) -> bool {
        let word: CharString = word.chars().collect();
        self.contains_exact_word(word.as_ref())
    }

    fn get_correct_capitalization_of(&self, word: &[char]) -> Option<&'_ [char]> {
        self.lookup(word).map(|(canonical, _)| canonical.as_slice())
    }

    fn get_word_from_id(&self, id: &WordId) -> Option<&[char]> {
        let index = self
            .id_index
            .get_or_init(|| {
                self.words
                    .iter()
                    .enumerate()
                    .map(|(index, (word, _))| (WordId::from_word_chars(word), index))
                    .collect()
            })
            .get(id)?;
        self.words.get(*index).map(|(word, _)| word.as_slice())
    }

    fn find_words_with_prefix(&self, prefix: &[char]) -> Vec<Cow<'_, [char]>> {
        let mut found = Vec::new();

        for (word, _) in &self.words {
            if let Some(item_prefix) = word.get(0..prefix.len())
                && item_prefix == prefix
            {
                found.push(Cow::Borrowed(word.as_slice()));
            }
        }

        found
    }

    fn find_words_with_common_prefix(&self, word: &[char]) -> Vec<Cow<'_, [char]>> {
        let mut found = Vec::new();

        for (item, _) in &self.words {
            if let Some(item_prefix) = word.get(0..item.len())
                && item_prefix == item.as_slice()
            {
                found.push(Cow::Borrowed(item.as_slice()));
            }
        }

        found
    }
}
