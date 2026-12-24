use rune::{Color, El, Span, rich};
use rune_kit::Kit;
use rune_theme_opencode::{scale, theme};

const KEYWORDS: [&str; 30] = [
    "import",
    "from",
    "export",
    "const",
    "let",
    "async",
    "await",
    "return",
    "if",
    "throw",
    "new",
    "class",
    "private",
    "readonly",
    "null",
    "this",
    "describe",
    "it",
    "expect",
    "true",
    "false",
    "type",
    "interface",
    "extends",
    "function",
    "name",
    "on",
    "jobs",
    "string",
    "boolean",
];
const TEXT_STEP: u8 = 11;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Token {
    Comment,
    Text,
    Keyword,
    Number,
    Function,
    Type,
}

pub fn code_line(code: &str, kit: &Kit) -> El {
    let spans = tokens(code)
        .into_iter()
        .map(|(start, end, token)| Span::new(start, end).color(token_color(token, kit)));

    rich(code.to_owned(), spans.collect()).color(kit.c.text_base).nowrap()
}

fn token_color(token: Token, kit: &Kit) -> Color {
    let syntax = theme(kit.dark);

    match token {
        Token::Comment => syntax.color("syntax-comment"),
        Token::Text => syntax.color("syntax-string"),
        Token::Keyword => syntax.color("syntax-keyword"),
        Token::Number => syntax.color("syntax-constant"),
        Token::Function => scale("blue", kit.dark, TEXT_STEP),
        Token::Type => syntax.color("syntax-type"),
    }
}

fn tokens(code: &str) -> Vec<(usize, usize, Token)> {
    let bytes = code.as_bytes();
    let mut found = vec![];
    let mut at = 0;

    while at < bytes.len() {
        let rest = &code[at..];
        let is_comment =
            rest.starts_with("//") || (rest.starts_with('#') && code[..at].trim().is_empty());

        if is_comment {
            found.push((at, code.len(), Token::Comment));
            break;
        }

        let first = bytes[at];
        let (length, token) = match first {
            b'\'' | b'"' | b'`' => match rest[1..].find(first as char) {
                Some(end) => (end + 2, Some(Token::Text)),
                None => (1, None),
            },
            b'0'..=b'9' => (word_length(rest), Some(Token::Number)),
            _ if is_word(first) => {
                let length = word_length(rest);

                (length, word_token(&rest[..length], &rest[length..]))
            }
            _ => (rest.chars().next().map_or(1, char::len_utf8), None),
        };

        found.extend(token.map(|token| (at, at + length, token)));
        at += length;
    }

    found
}

fn word_token(word: &str, after: &str) -> Option<Token> {
    if KEYWORDS.contains(&word) {
        return Some(Token::Keyword);
    }

    if after.starts_with('(') {
        return Some(Token::Function);
    }

    word.starts_with(|first: char| first.is_ascii_uppercase()).then_some(Token::Type)
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

fn word_length(text: &str) -> usize {
    text.bytes().take_while(|&byte| is_word(byte)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(code: &str) -> Vec<(&str, Token)> {
        tokens(code).into_iter().map(|(start, end, token)| (&code[start..end], token)).collect()
    }

    #[test]
    fn colors_each_kind_of_word() {
        assert_eq!(
            words("export function toggle(todo: Todo) { // flip 'it'"),
            [
                ("export", Token::Keyword),
                ("function", Token::Keyword),
                ("toggle", Token::Function),
                ("Todo", Token::Type),
                ("// flip 'it'", Token::Comment),
            ]
        );
        assert_eq!(words("# title"), [("# title", Token::Comment)]);
        assert_eq!(words("x = 'é' + 12"), [("'é'", Token::Text), ("12", Token::Number)]);
        assert_eq!(words("it's"), [("it", Token::Keyword)]);
    }
}
