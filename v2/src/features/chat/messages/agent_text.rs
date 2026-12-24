use rune::{El, Span, rich};
use rune_kit::Kit;

const CODE_PADDING: f32 = 0.0;
const THIN_SPACE: char = '\u{202f}';

pub fn agent_text(words: &str, kit: &Kit) -> El {
    let (plain, spans) = marked_up(words, kit);

    rich(plain, spans).font(kit.ty.body).color(kit.c.text_base).wrap()
}

pub fn marked_up(words: &str, kit: &Kit) -> (String, Vec<Span>) {
    let mut plain = String::new();
    let mut spans = vec![];

    for (index, part) in words.split('`').enumerate() {
        let is_code = index % 2 == 1;
        let start = plain.len();

        if is_code {
            plain.push_str(&format!("{THIN_SPACE}{part}{THIN_SPACE}"));
            spans.push(code_span(start, plain.len(), kit));
        } else {
            plain.push_str(part);
        }
    }

    (plain, spans)
}

fn code_span(start: usize, end: usize, kit: &Kit) -> Span {
    Span::new(start, end).mono().size(kit.ty.mono.size).bg(kit.c.layer_03, CODE_PADDING)
}
