//! Lightweight named-entity and multiword-expression detection.
//!
//! Spanish proper names are an open class, so Jacinto should not keep expanding
//! its word list forever. This module groups capitalized sequences, acronyms and
//! URL-like tokens into name spans. Rules can then decide whether to skip them
//! or apply additional context.

use crate::{CharStringExt, Span, Token, TokenKind};

/// A name span over word indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameSpan {
    /// Inclusive start word index.
    pub start: usize,
    /// Exclusive end word index.
    pub end: usize,
}

impl NameSpan {
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    pub fn contains(&self, word: usize) -> bool {
        word >= self.start && word < self.end
    }
}

static NAME_STOPWORDS: &[&str] = &[
    "soy", "eres", "es", "somos", "sois", "son", "era", "eran", "fue", "fueron", "está", "están",
    "estaba", "estaban", "he", "has", "ha", "hemos", "habéis", "han", "hay", "hola", "pero", "sin",
    "con", "por", "para", "como", "cuando", "donde", "porque", "aunque", "si", "no", "sí",
    "también", "ya", "más", "muy",
];

static CONNECTORS: &[&str] = &[
    "de", "del", "la", "las", "los", "y", "e", "of", "the", "and", "von", "van", "der", "die",
    "das", "da", "do", "dos", "das",
];

fn metadata(token: &Token) -> Option<&crate::DictWordMetadata> {
    token.kind.as_word()?.as_ref()
}

pub fn is_url_like(token: &Token) -> bool {
    matches!(
        token.kind,
        TokenKind::Url | TokenKind::Hostname | TokenKind::EmailAddress
    )
}

pub fn is_acronym(token: &Token, source: &[char]) -> bool {
    let text = token.get_ch(source);
    let letters: Vec<char> = text.iter().copied().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2
        && letters.iter().all(|c| c.is_uppercase())
        && !text.iter().all(|c| c.is_whitespace())
}

fn has_internal_uppercase(text: &[char]) -> bool {
    text.iter().skip(1).any(|c| c.is_uppercase())
}

fn is_capitalized(text: &[char]) -> bool {
    text.first().is_some_and(|c| c.is_uppercase())
}

fn is_connector(token: &Token, source: &[char]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(CONNECTORS)
}

pub fn is_reliable_name(token: &Token, source: &[char]) -> bool {
    if is_url_like(token) || is_acronym(token, source) {
        return true;
    }
    let text = token.get_ch(source);
    token.kind.is_proper_noun() || has_internal_uppercase(text)
}

fn is_strong_name(token: &Token, source: &[char]) -> bool {
    if is_url_like(token) || is_acronym(token, source) {
        return true;
    }
    let text = token.get_ch(source);
    if !is_capitalized(text) {
        return false;
    }
    metadata(token).is_some_and(|meta| {
        meta.noun
            .as_ref()
            .is_some_and(|noun| noun.is_proper == Some(true))
            || meta.pos_tag == Some(crate::pos::brill::UPOS::PROPN)
    }) || has_internal_uppercase(text)
}

fn is_name_word(token: &Token, source: &[char]) -> bool {
    if token.kind.is_determiner() {
        return false;
    }
    let lower = token.get_ch(source).to_lower();
    if NAME_STOPWORDS
        .iter()
        .any(|word| lower.as_ref().eq_str(word))
    {
        return false;
    }
    is_url_like(token) || is_acronym(token, source) || is_capitalized(token.get_ch(source))
}

/// Find name spans over a slice of word tokens.
pub fn word_name_spans(words: &[&Token], source: &[char]) -> Vec<NameSpan> {
    let strong: Vec<bool> = words
        .iter()
        .map(|word| is_strong_name(word, source))
        .collect();
    let mut covered = vec![false; words.len()];
    let mut spans = Vec::new();

    for i in 0..words.len() {
        if !strong[i] || covered[i] {
            continue;
        }

        let mut start = i;
        let mut end = i + 1;

        // Extend right over capitalized words or connector + capitalized word.
        while end < words.len() {
            if is_name_word(words[end], source) {
                end += 1;
                continue;
            }
            if is_connector(words[end], source)
                && end + 1 < words.len()
                && is_name_word(words[end + 1], source)
            {
                end += 2;
                continue;
            }
            break;
        }

        // Extend left over capitalized words or connector + capitalized word.
        while start > 0 {
            if is_name_word(words[start - 1], source) {
                start -= 1;
                continue;
            }
            if start >= 2
                && is_connector(words[start - 1], source)
                && is_name_word(words[start - 2], source)
            {
                start -= 2;
                continue;
            }
            break;
        }

        for flag in &mut covered[start..end] {
            *flag = true;
        }
        spans.push(NameSpan { start, end });
    }

    spans
}

/// Find name spans over a sentence's word tokens.
pub fn sentence_word_name_spans(sentence: &[Token], source: &[char]) -> Vec<NameSpan> {
    let words: Vec<&Token> = sentence
        .iter()
        .filter(|token| token.kind.is_word_like())
        .collect();
    word_name_spans(&words, source)
}

/// Convert word name spans into character spans for document-level rules.
pub fn name_char_spans(sentence: &[Token], source: &[char]) -> Vec<Span<char>> {
    let words: Vec<&Token> = sentence
        .iter()
        .filter(|token| token.kind.is_word_like())
        .collect();
    word_name_spans(&words, source)
        .into_iter()
        .filter_map(|span| {
            let first = words.get(span.start)?;
            let last = words.get(span.end.checked_sub(1)?)?;
            Some(Span::new(first.span.start, last.span.end))
        })
        .collect()
}

/// Character spans for names that are reliable enough to suppress spellchecking
/// or word-boundary repairs. A lone unknown capitalized word is not reliable:
/// it may simply be a typo such as `Quieroh`.
pub fn reliable_name_char_spans(sentence: &[Token], source: &[char]) -> Vec<Span<char>> {
    let words: Vec<&Token> = sentence
        .iter()
        .filter(|token| token.kind.is_word_like())
        .collect();
    word_name_spans(&words, source)
        .into_iter()
        .filter(|span| {
            span.len() > 1
                || (span.start..span.end).any(|index| {
                    words
                        .get(index)
                        .is_some_and(|w| is_reliable_name(w, source))
                })
        })
        .filter_map(|span| {
            let first = words.get(span.start)?;
            let last = words.get(span.end.checked_sub(1)?)?;
            Some(Span::new(first.span.start, last.span.end))
        })
        .collect()
}

/// Character spans for multiword names, acronyms or mixed-case brands.
/// Single unknown capitalized words are intentionally excluded.
pub fn strong_name_char_spans(sentence: &[Token], source: &[char]) -> Vec<Span<char>> {
    let words: Vec<&Token> = sentence
        .iter()
        .filter(|token| token.kind.is_word_like())
        .collect();
    word_name_spans(&words, source)
        .into_iter()
        .filter(|span| {
            span.len() > 1
                || (span.start..span.end).any(|index| {
                    words.get(index).is_some_and(|word| {
                        is_acronym(word, source) || has_internal_uppercase(word.get_ch(source))
                    })
                })
        })
        .filter_map(|span| {
            let first = words.get(span.start)?;
            let last = words.get(span.end.checked_sub(1)?)?;
            Some(Span::new(first.span.start, last.span.end))
        })
        .collect()
}

/// Whether a word index belongs to any name span.
pub fn in_name_span(spans: &[NameSpan], word: usize) -> Option<NameSpan> {
    spans.iter().copied().find(|span| span.contains(word))
}

#[cfg(test)]
mod tests {
    use super::{NameSpan, is_acronym, word_name_spans};
    use crate::{Document, TokenStringExt};

    fn spans(text: &str) -> Vec<NameSpan> {
        let document = Document::new_plain_english_curated(text);
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        word_name_spans(&words, document.get_source())
    }

    #[test]
    fn finds_single_toponym() {
        let spans = spans("Vivió en Filipinas.");
        assert!(spans.iter().any(|span| span.contains(2)));
    }

    #[test]
    fn finds_multiword_institution() {
        let spans = spans("La Real Academia Española publicó el diccionario.");
        assert!(spans.iter().any(|span| span.start == 1 && span.end == 4));
    }

    #[test]
    fn finds_country_pair() {
        let spans = spans("Vivió en Estados Unidos.");
        assert!(spans.iter().any(|span| span.start == 2 && span.end == 4));
    }

    #[test]
    fn detects_acronym() {
        let document = Document::new_plain_english_curated("ASALE publicó.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
        assert!(is_acronym(words[0], document.get_source()));
    }
}
