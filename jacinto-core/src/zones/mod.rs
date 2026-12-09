//! Lightweight document-zone classification.
//!
//! Real documents contain prose mixed with headings, tables, references,
//! URLs and foreign quotations. Grammar rules should only run on prose.

use crate::{CharStringExt, Token, TokenKind, TokenStringExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Prose,
    Heading,
    Reference,
    Table,
    Foreign,
    Url,
}

static REFERENCE_MARKERS: &[&str] = &[
    "isbn",
    "issn",
    "doi",
    "oclc",
    "consultado",
    "archivado",
    "recuperado",
    "wayback",
    "http://",
    "https://",
    "www.",
    "pp.",
    "vol.",
    "et al.",
    "op. cit.",
    "ibid.",
];

static FOREIGN_MARKERS: &[&str] = &[
    "the", "of", "and", "for", "with", "from", "this", "that", "these", "those", "is", "are",
    "was", "were", "be", "been", "by", "on", "in", "at", "as", "or", "not", "les", "des", "du",
    "et", "une", "un", "dans", "pour", "avec", "sur", "par", "est", "sont", "der", "die", "das",
    "und", "mit", "von", "zu", "den", "dem", "ein", "eine", "ist", "sind", "he", "she", "it",
    "they", "we", "you", "coming", "tomorrow", "vient", "demain", "kommt", "morgen", "ich", "du",
    "nicht", "il", "elle", "nous", "vous", "que", "qui", "della", "delle", "degli", "nel", "nella",
    "dei", "che", "per", "con", "non", "sono", "una",
];

static SPANISH_MARKERS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "de", "del", "al", "a", "en", "y", "o", "u", "que",
    "quien", "quienes", "cual", "cuales", "como", "cuando", "donde", "por", "para", "con", "sin",
    "sobre", "entre", "hasta", "desde", "es", "son", "era", "fue", "ser", "estar", "está", "están",
    "hay", "ha", "han", "no", "sí", "se", "su", "sus", "mi", "mis", "tu", "tus", "me", "te", "nos",
    "les", "le", "lo", "esta", "este", "estos", "estas", "eso", "esa", "esos", "esas", "más",
    "pero", "porque", "también", "muy", "ya", "todo", "toda", "todos", "todas", "otro", "otra",
    "otros", "otras",
];

static ABBREVIATIONS: &[&str] = &[
    "a", "c", "m", "n", "h", "e", "p", "pp", "vol", "vols", "ed", "eds", "trad", "comp", "coord",
    "dir", "pról", "introd", "cap", "núm", "n.º", "etc", "vid", "cf", "ibid", "ibíd", "op", "cit",
    "sig", "ss", "s", "d", "dr", "dra", "sr", "sra", "srta", "ud", "vd", "ee.uu", "ee", "uu",
    "fig", "figs", "tab", "ap", "aprox", "pág", "págs", "km", "cm", "mm", "kg", "g", "ind", "pret",
    "perf", "simp", "sg", "pl", "gen", "dat", "ac", "nom", "voc", "abl", "ppmv",
];

fn text(sentence: &[Token], source: &[char]) -> String {
    sentence
        .span()
        .map(|span| span.get_content_string(source))
        .unwrap_or_default()
}

fn words(sentence: &[Token], source: &[char]) -> Vec<String> {
    sentence
        .iter()
        .filter(|token| token.kind.is_word())
        .map(|token| String::from_iter(token.get_ch(source)).to_lowercase())
        .collect()
}

fn has_url_token(sentence: &[Token]) -> bool {
    sentence.iter().any(|token| {
        matches!(
            token.kind,
            TokenKind::Url | TokenKind::Hostname | TokenKind::EmailAddress
        )
    })
}

pub fn is_heading(sentence: &[Token], source: &[char]) -> bool {
    sentence
        .iter()
        .any(|token| matches!(token.kind, TokenKind::HeadingStart))
        || {
            let text = text(sentence, source);
            let trimmed = text.trim_start();
            trimmed.starts_with("==") || trimmed.starts_with("# ")
        }
}

pub fn is_table(sentence: &[Token], source: &[char]) -> bool {
    let text = text(sentence, source);
    text.chars().filter(|c| *c == '|').count() >= 2
        || text.chars().filter(|c| *c == '{' || *c == '}').count() >= 2
}

fn looks_like_domain(text: &str) -> bool {
    text.split_whitespace().any(|token| {
        let token = token.trim_matches(|c: char| {
            matches!(
                c,
                '(' | ')' | '[' | ']' | '{' | '}' | '«' | '»' | ',' | ';' | ':' | '"' | '\''
            )
        });
        let parts: Vec<&str> = token.split('.').collect();
        parts.len() >= 2
            && parts.iter().all(|part| {
                !part.is_empty()
                    && part.len() <= 24
                    && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
            && parts.last().is_some_and(|tld| {
                (2..=6).contains(&tld.len()) && tld.chars().all(|c| c.is_ascii_alphabetic())
            })
    })
}

pub fn is_reference(sentence: &[Token], source: &[char]) -> bool {
    if has_url_token(sentence) {
        return true;
    }
    let raw = text(sentence, source);
    if looks_like_domain(&raw) {
        return true;
    }
    let lower = raw.to_lowercase();
    REFERENCE_MARKERS
        .iter()
        .any(|marker| lower.contains(marker))
        || {
            let text = text(sentence, source);
            let digits = text.chars().filter(|c| c.is_ascii_digit()).count();
            let letters = text.chars().filter(|c| c.is_alphabetic()).count();
            digits > 6 && letters > 0 && digits * 3 > letters
        }
}

pub fn is_foreign(sentence: &[Token], source: &[char]) -> bool {
    let words = words(sentence, source);
    let foreign = words
        .iter()
        .filter(|word| FOREIGN_MARKERS.contains(&word.as_str()))
        .count();
    let spanish = words
        .iter()
        .filter(|word| SPANISH_MARKERS.contains(&word.as_str()))
        .count();
    foreign >= 2 && spanish == 0
}

pub fn sentence_zone(sentence: &[Token], source: &[char]) -> Zone {
    if is_heading(sentence, source) {
        Zone::Heading
    } else if is_table(sentence, source) {
        Zone::Table
    } else if is_reference(sentence, source) {
        Zone::Reference
    } else if has_url_token(sentence) {
        Zone::Url
    } else if is_foreign(sentence, source) {
        Zone::Foreign
    } else {
        Zone::Prose
    }
}

pub fn is_prose(sentence: &[Token], source: &[char]) -> bool {
    sentence_zone(sentence, source) == Zone::Prose
}

/// Whether the sentence explicitly identifies a foreign-language quotation,
/// gloss or title, e.g. `(en inglés: ...)` or `en latín`.
pub fn mentions_foreign_language(sentence: &[Token], source: &[char]) -> bool {
    const MARKERS: &[&str] = &[
        "en inglés",
        "en latín",
        "en francés",
        "en italiano",
        "en alemán",
        "en portugués",
        "en griego",
        "en árabe",
        "en neerlandés",
        "en ruso",
        "en euskera",
        "en catalán",
        "en gallego",
        "en occitano",
        "en sánscrito",
        "en náhuatl",
        "en maya",
        "en quechua",
        "en hebreo",
        "en chino",
        "en japonés",
        "en turco",
        "en persa",
        "latín",
        "latina",
        "latinas",
        "italiano",
        "italiana",
        "alemán",
        "alemana",
        "francés",
        "francesa",
        "inglés",
        "inglesa",
    ];
    let lower = text(sentence, source).to_lowercase();
    MARKERS.iter().any(|marker| lower.contains(marker))
}

/// Whether the word sits inside quotation marks or brackets.
pub fn inside_quotation_or_parenthesis(sentence: &[Token], source: &[char], word: &Token) -> bool {
    let Some(span) = sentence.span() else {
        return false;
    };
    let end = word.span.start.min(span.end);
    let mut angle = 0i32;
    let mut double = 0i32;
    let mut single = 0i32;
    let mut parentheses = 0i32;
    let mut brackets = 0i32;
    let mut ascii_quote = false;

    for &c in &source[span.start..end] {
        match c {
            '«' => angle += 1,
            '»' => angle -= 1,
            '“' => double += 1,
            '”' => double -= 1,
            '‘' => single += 1,
            '’' => single -= 1,
            '"' => ascii_quote = !ascii_quote,
            '(' => parentheses += 1,
            ')' => parentheses -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            _ => {}
        }
    }

    angle > 0 || double > 0 || single > 0 || ascii_quote || parentheses > 0 || brackets > 0
}

/// Whether the word is joined to a neighbouring token by a hyphen, as in
/// `flyer-and-bobbin` or `político-social`.
pub fn is_hyphen_chain_member(word: &Token, source: &[char]) -> bool {
    word.span.start > 0 && source.get(word.span.start - 1) == Some(&'-')
        || source.get(word.span.end) == Some(&'-')
}

/// Whether the word belongs to a dotted domain or URL fragment such as
/// `oesi.cervantes.es`.
pub fn is_in_domain(word: &Token, source: &[char]) -> bool {
    let mut start = word.span.start;
    while start > 0 && !source[start - 1].is_whitespace() {
        start -= 1;
    }
    let mut end = word.span.end;
    while end < source.len() && !source[end].is_whitespace() {
        end += 1;
    }
    let run: String = source[start..end].iter().collect();
    looks_like_domain(&run)
}

/// Whether the word is a deliberately marked non-word, such as the starred
/// reconstructions `*indouropeo` or `*ahura`.
pub fn is_marked_form(word: &Token, source: &[char]) -> bool {
    let mut index = word.span.start;
    while index > 0 {
        index -= 1;
        match source.get(index) {
            Some(' ' | '\t' | '\n' | '\r') => continue,
            Some('*') => return true,
            _ => return false,
        }
    }
    false
}

pub fn is_abbreviation(token: &Token, source: &[char]) -> bool {
    let lower = token.get_ch(source).to_lower();
    let text = lower.as_ref();
    let text_string: String = text.iter().collect();
    if ABBREVIATIONS.iter().any(|abbr| text_string == *abbr) {
        return true;
    }
    let raw: String = token.get_ch(source).iter().collect();
    if raw.ends_with('.') && raw.chars().count() <= 5 {
        return true;
    }
    if raw.chars().count() <= 1 {
        return true;
    }
    // Short consonant-only forms such as `sg`, `rr`, `tl`, `pp`, `ppmv`.
    raw.chars().count() <= 4
        && raw.chars().all(|c| c.is_ascii_alphabetic())
        && !raw
            .chars()
            .any(|c| "aeiouáéíóúü".contains(c.to_ascii_lowercase()))
}

pub fn is_symbol_like(token: &Token, source: &[char]) -> bool {
    token.get_ch(source).iter().any(|c| {
        !c.is_alphabetic()
            && !c.is_ascii_digit()
            && !matches!(c, '\'' | '-' | '_' | '/' | '.' | 'º' | 'ª')
    })
}

pub fn has_non_spanish_letters(token: &Token, source: &[char]) -> bool {
    token.get_ch(source).iter().any(|c| {
        c.is_alphabetic()
            && !c.is_ascii_alphabetic()
            && !matches!(
                c,
                'á' | 'é'
                    | 'í'
                    | 'ó'
                    | 'ú'
                    | 'ü'
                    | 'ñ'
                    | 'Á'
                    | 'É'
                    | 'Í'
                    | 'Ó'
                    | 'Ú'
                    | 'Ü'
                    | 'Ñ'
            )
    })
}

pub fn is_word_artifact(token: &Token, source: &[char]) -> bool {
    let text = token.get_ch(source);
    text.is_empty()
        || text.iter().any(|c| {
            matches!(
                c,
                '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' | '\u{2060}' | '\u{00AD}'
            )
        })
}

#[cfg(test)]
mod tests {
    use super::{Zone, is_abbreviation, sentence_zone};
    use crate::{Document, TokenStringExt};

    fn zone(text: &str) -> Zone {
        let document = Document::new_plain_english_curated(text);
        let sentence = document.iter_sentences().next().unwrap();
        sentence_zone(sentence, document.get_source())
    }

    #[test]
    fn detects_reference() {
        assert_eq!(
            zone("Consultado el 3 de mayo de 2020. ISBN 978-84-376-0494-7."),
            Zone::Reference
        );
    }

    #[test]
    fn detects_foreign_text() {
        assert_eq!(
            zone("The origin of the species and the role of climate is complex."),
            Zone::Foreign
        );
    }

    #[test]
    fn leaves_prose_alone() {
        assert_eq!(
            zone("El español es una lengua romance de la península ibérica."),
            Zone::Prose
        );
    }

    #[test]
    fn detects_abbreviation() {
        let document = Document::new_plain_english_curated("Vid. pág. 42.");
        let sentence = document.iter_sentences().next().unwrap();
        let words: Vec<_> = sentence.iter_words().collect();
        assert!(is_abbreviation(words[0], document.get_source()));
    }
}
