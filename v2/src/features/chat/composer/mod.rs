mod buttons;
mod skills;
mod view;

use rune::TextEdit;

pub use view::composer;

#[derive(Default)]
pub struct Composer {
    pub text: TextEdit,
    skill: Option<String>,
    picked: usize,
    dismissed: Option<String>,
}

impl Composer {
    pub fn take_text(&mut self) -> String {
        let text = self.text.text.trim().to_owned();
        self.text.replace_text("");

        text
    }

    pub fn take_question(&mut self) -> String {
        let text = self.take_text();

        match self.skill.take() {
            Some(skill) => format!("/{skill} {text}").trim().to_owned(),
            None => text,
        }
    }

    fn can_send(&self) -> bool {
        self.has_text() || self.skill.is_some()
    }

    fn has_text(&self) -> bool {
        !self.text.text.trim().is_empty()
    }

    fn skill_query(&self) -> Option<&str> {
        let text = &self.text.text;

        if self.skill.is_some() || self.dismissed.as_ref() == Some(text) {
            return None;
        }

        let (before, query) = text.rsplit_once('/')?;
        let starts_a_word = before.is_empty() || before.ends_with(char::is_whitespace);
        let is_name = query.chars().all(|letter| letter.is_alphanumeric() || "_-".contains(letter));

        (starts_a_word && is_name).then_some(query)
    }

    fn choose_skill(&mut self, name: &str) {
        let kept = self.text.text.rsplit_once('/').map_or("", |(before, _)| before).to_owned();
        self.text.replace_text(&kept);
        self.skill = Some(name.into());
        self.picked = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_skill_being_typed() {
        let mut composer = Composer::default();
        let query = |composer: &mut Composer, text: &str| {
            composer.text = TextEdit::new(text);
            composer.skill_query().map(str::to_owned)
        };

        assert_eq!(query(&mut composer, "/rel"), Some("rel".into()));
        assert_eq!(query(&mut composer, "please /"), Some("".into()));
        assert_eq!(query(&mut composer, "src/todos"), None);
        assert_eq!(query(&mut composer, "/rel notes"), None);

        composer.text = TextEdit::new("now /rel");
        composer.choose_skill("release-notes");
        assert_eq!(composer.text.text, "now ");
        assert_eq!(composer.skill_query(), None);
    }

    #[test]
    fn a_chosen_skill_starts_the_question() {
        let mut composer = Composer { text: TextEdit::new(" for v2 "), ..Composer::default() };
        composer.choose_skill("release-notes");
        composer.text = TextEdit::new(" for v2 ");

        assert_eq!(composer.take_question(), "/release-notes for v2");
        assert!(!composer.can_send());
    }
}
