use crate::{TokenKind, linting::Suggestion};

/// Gets synonyms for a provided word.
///
/// The thesaurus has been removed from Jacinto; this always returns [`None`].
pub fn get_synonyms(_word: &str) -> Option<Vec<&str>> {
    None
}

/// Gets synonyms for a provided word, sorted by relevance.
///
/// The thesaurus has been removed from Jacinto; this always returns [`None`].
pub fn get_synonyms_sorted(_word: &str, _token: &TokenKind) -> Option<Vec<&'static str>> {
    None
}

/// Helper method to provide synonym replacement suggestions for the provided word.
///
/// The thesaurus has been removed from Jacinto; this always returns an empty iterator.
pub fn get_synonym_replacement_suggestions(
    _word: &str,
    _token: &TokenKind,
) -> impl Iterator<Item = Suggestion> {
    std::iter::empty()
}
