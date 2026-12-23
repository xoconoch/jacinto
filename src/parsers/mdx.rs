use super::{Markdown, MarkdownOptions, Parser};
use crate::Token;

/// A parser for MDX files.
///
/// MDX is Markdown with JSX components and JavaScript expressions embedded in
/// it. This parser removes that non-prose syntax before delegating to the
/// [`Markdown`] parser so that imports, component names, and expression code
/// are not spell-checked.
#[derive(Default, Clone, Debug, Copy)]
pub struct Mdx {
    options: MarkdownOptions,
}

impl Mdx {
    pub fn new(options: MarkdownOptions) -> Self {
        Self { options }
    }
}

impl Parser for Mdx {
    fn parse(&self, source: &[char]) -> Vec<Token> {
        let masked = mask_mdx(source);
        Markdown::new(self.options).parse(&masked)
    }
}

/// Replace MDX-only syntax with whitespace while keeping the source length
/// identical, so spans from the Markdown parser still point into the original
/// document.
fn mask_mdx(source: &[char]) -> Vec<char> {
    let mut masked = source.to_vec();
    let mut cursor = 0;

    while cursor < source.len() {
        if is_line_start(source, cursor) {
            if let Some(end) = fenced_code_block_end(source, cursor) {
                // Code blocks are already ignored by the Markdown parser.
                cursor = end;
                continue;
            }

            if let Some(end) = esm_statement_end(source, cursor) {
                mask_range(&mut masked, cursor, end);
                cursor = end;
                continue;
            }
        }

        match source[cursor] {
            '`' => cursor = inline_code_end(source, cursor),
            '<' => {
                if let Some(end) = jsx_tag_end(source, cursor) {
                    mask_range(&mut masked, cursor, end);
                    cursor = end;
                } else {
                    cursor += 1;
                }
            }
            '{' => {
                let end = expression_end(source, cursor);
                mask_range(&mut masked, cursor, end);
                cursor = end;
            }
            _ => cursor += 1,
        }
    }

    masked
}

const MASK_CHAR: char = '\u{00A0}';

fn mask_range(chars: &mut [char], start: usize, end: usize) {
    let end = end.min(chars.len());

    for c in &mut chars[start..end] {
        if *c != '\n' && *c != '\r' {
            // Use a non-breaking space rather than a plain space so masked
            // JSX at the start of a line cannot turn the remaining prose into
            // an indented Markdown code block.
            *c = MASK_CHAR;
        }
    }
}

fn is_line_start(source: &[char], index: usize) -> bool {
    index == 0 || source[index - 1] == '\n'
}

fn line_end(source: &[char], start: usize) -> usize {
    source[start..]
        .iter()
        .position(|c| *c == '\n')
        .map_or(source.len(), |offset| start + offset)
}

fn next_line_start(source: &[char], start: usize) -> usize {
    let end = line_end(source, start);
    if end < source.len() { end + 1 } else { end }
}

fn leading_indent_end(source: &[char], start: usize) -> usize {
    let mut cursor = start;

    while cursor < source.len() && source[cursor] == ' ' && cursor - start < 4 {
        cursor += 1;
    }

    cursor
}

fn starts_with(source: &[char], start: usize, needle: &str) -> bool {
    needle
        .chars()
        .enumerate()
        .all(|(offset, expected)| source.get(start + offset) == Some(&expected))
}

/// Return the position just past the closing fence of a fenced code block, or
/// `None` when no fence starts at `start`.
fn fenced_code_block_end(source: &[char], start: usize) -> Option<usize> {
    let marker_start = leading_indent_end(source, start);

    if marker_start - start >= 4 {
        return None;
    }

    let marker = *source.get(marker_start)?;

    if marker != '`' && marker != '~' {
        return None;
    }

    let mut opening_end = marker_start;

    while opening_end < source.len() && source[opening_end] == marker {
        opening_end += 1;
    }

    let fence_len = opening_end - marker_start;

    if fence_len < 3 {
        return None;
    }

    let mut line_start = next_line_start(source, opening_end);

    while line_start < source.len() {
        let candidate_start = leading_indent_end(source, line_start);

        if candidate_start - line_start < 4 {
            let mut candidate_end = candidate_start;

            while candidate_end < source.len() && source[candidate_end] == marker {
                candidate_end += 1;
            }

            if candidate_end - candidate_start >= fence_len {
                let rest = &source[candidate_end..line_end(source, candidate_end)];
                if rest.iter().all(|c| c.is_whitespace()) {
                    return Some(next_line_start(source, candidate_end));
                }
            }
        }

        line_start = next_line_start(source, line_start);
    }

    Some(source.len())
}

/// Return the position just past an MDX ESM `import` or `export` statement, or
/// `None` when no such statement starts at `start`.
fn esm_statement_end(source: &[char], start: usize) -> Option<usize> {
    let keyword_start = leading_indent_end(source, start);

    if keyword_start - start >= 4 {
        return None;
    }

    let keyword = ["import", "export"]
        .into_iter()
        .find(|keyword| starts_with(source, keyword_start, keyword))?;

    let after_keyword = keyword_start + keyword.len();
    if let Some(next) = source.get(after_keyword)
        && !(next.is_whitespace() || *next == '{' || *next == '*')
    {
        return None;
    }

    Some(statement_end(source, start))
}

/// Scan a JavaScript statement, following it across newlines while brackets or
/// template literals remain open.
fn statement_end(source: &[char], start: usize) -> usize {
    let mut cursor = start;
    let mut depth = 0usize;
    let mut quote: Option<char> = None;

    while cursor < source.len() {
        let c = source[cursor];

        if let Some(q) = quote {
            if c == '\\' {
                cursor = (cursor + 2).min(source.len());
                continue;
            }

            if c == q {
                quote = None;
            } else if c == '\n' && q != '`' {
                // Single- and double-quoted JavaScript strings cannot span
                // lines, so recover from a missing closing quote.
                quote = None;
            }

            cursor += 1;
            continue;
        }

        match c {
            '"' | '\'' | '`' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '\n' if depth == 0 => return cursor + 1,
            _ => (),
        }

        cursor += 1;
    }

    source.len()
}

/// Return the position just past an inline code span, or just past the opening
/// backticks when the span has no closing run.
fn inline_code_end(source: &[char], start: usize) -> usize {
    let mut opening_end = start;

    while opening_end < source.len() && source[opening_end] == '`' {
        opening_end += 1;
    }

    let run_len = opening_end - start;
    let mut cursor = opening_end;

    while cursor < source.len() {
        if source[cursor] != '`' {
            cursor += 1;
            continue;
        }

        let mut closing_end = cursor;

        while closing_end < source.len() && source[closing_end] == '`' {
            closing_end += 1;
        }

        if closing_end - cursor == run_len {
            return closing_end;
        }

        cursor = closing_end;
    }

    opening_end
}

/// Return the position just past a JSX tag, or `None` when the angle bracket
/// does not begin a tag.
fn jsx_tag_end(source: &[char], start: usize) -> Option<usize> {
    let mut cursor = start + 1;

    if source.get(cursor) == Some(&'/') {
        cursor += 1;
    }

    let first = *source.get(cursor)?;

    if first == '>' {
        return Some(cursor + 1);
    }

    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }

    let mut quote: Option<char> = None;
    let mut brace_depth = 0usize;

    while cursor < source.len() {
        let c = source[cursor];

        if let Some(q) = quote {
            if c == '\\' {
                cursor = (cursor + 2).min(source.len());
                continue;
            }

            if c == q {
                quote = None;
            }

            cursor += 1;
            continue;
        }

        match c {
            '"' | '\'' | '`' => quote = Some(c),
            '{' => brace_depth += 1,
            '}' if brace_depth > 0 => brace_depth -= 1,
            '>' if brace_depth == 0 => return Some(cursor + 1),
            '<' if brace_depth == 0 => return None,
            _ => (),
        }

        cursor += 1;
    }

    None
}

/// Return the position just past a JSX expression. When the braces are never
/// closed, only mask the opening brace so prose after it is still checked.
fn expression_end(source: &[char], start: usize) -> usize {
    let mut cursor = start + 1;
    let mut depth = 1usize;
    let mut quote: Option<char> = None;

    while cursor < source.len() {
        let c = source[cursor];

        if let Some(q) = quote {
            if c == '\\' {
                cursor = (cursor + 2).min(source.len());
                continue;
            }

            if c == q {
                quote = None;
            }

            cursor += 1;
            continue;
        }

        match c {
            '"' | '\'' | '`' => quote = Some(c),
            '/' if source.get(cursor + 1) == Some(&'/') => {
                cursor = line_end(source, cursor);
                continue;
            }
            '/' if source.get(cursor + 1) == Some(&'*') => {
                let mut end = cursor + 2;

                while end + 1 < source.len() && !(source[end] == '*' && source[end + 1] == '/') {
                    end += 1;
                }

                cursor = (end + 2).min(source.len());
                continue;
            }
            '{' => depth += 1,
            '}' => {
                depth -= 1;

                if depth == 0 {
                    return cursor + 1;
                }
            }
            _ => (),
        }

        cursor += 1;
    }

    start + 1
}

#[cfg(test)]
mod tests {
    use super::Mdx;
    use crate::TokenStringExt;
    use crate::parsers::Parser;

    fn words(source: &str) -> Vec<String> {
        let chars: Vec<char> = source.chars().collect();
        let tokens = Mdx::default().parse(&chars);

        tokens
            .iter_words()
            .map(|token| token.span.get_content(&chars).iter().collect())
            .collect()
    }

    #[test]
    fn parses_plain_prose() {
        assert_eq!(words("Hola, mundo."), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_imports() {
        let source = r#"import { Callout } from "./callout"

Hola, mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_multiline_imports() {
        let source = r#"import {
  Callout,
  Note,
} from "./components"

Hola, mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_exports() {
        let source = r#"export const metadata = {
  title: "Prueba",
}

Hola, mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_component_tags() {
        let source = r#"<Callout tipo="info">Hola, mundo.</Callout>"#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_self_closing_components() {
        let source = r#"Hola <Icon name="sol" /> mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_fragment_tags() {
        assert_eq!(words("<>Hola, mundo.</>"), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_expressions() {
        let source = "Hola, {nombre} mundo.";

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_nested_expressions() {
        let source = r#"Hola, {foo({ bar: "}" })} mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_jsx_comments() {
        let source = "{/* este comentario no se corrige */} Hola, mundo.";

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_inline_code() {
        let source = "Hola `<Callout>{nombre}</Callout>` mundo.";

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_fenced_code() {
        let source = r#"```jsx
import { Callout } from "./callout"

<Callout>{nombre}</Callout>
```

Hola, mundo."#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn ignores_multiline_tags() {
        let source = r#"<Callout
  tipo="info"
>
Hola, mundo.
</Callout>"#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn keeps_comparisons() {
        assert_eq!(words("3 < 4 y 5 > 2"), ["y"]);
    }

    #[test]
    fn keeps_braces_open_when_unmatched() {
        let source = "Hola { mundo.";

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn keeps_links_and_emphasis() {
        let source = r#"Un [enlace](https://example.com) y *énfasis*."#;

        assert_eq!(words(source), ["Un", "enlace", "y", "énfasis"]);
    }

    #[test]
    fn indented_component_children_are_linted() {
        let source = r#"<Callout>
  Hola, mundo.
</Callout>"#;

        assert_eq!(words(source), ["Hola", "mundo"]);
    }

    #[test]
    fn spans_still_point_to_original_text() {
        let source = "Hola {nombre} mundo.";
        let chars: Vec<char> = source.chars().collect();
        let tokens = Mdx::default().parse(&chars);

        let last_word = tokens.iter_words().last().expect("expected a word token");

        assert_eq!(
            last_word
                .span
                .get_content(&chars)
                .iter()
                .collect::<String>(),
            "mundo"
        );
    }
}
