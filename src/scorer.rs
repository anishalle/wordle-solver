use crate::vocab::{Letter, State, Vocab};

#[derive(Default)]
pub struct Scorer<'a> {
    _vocab: Vocab<'a>,

    hints: Vec<[Letter; 5]>, // 0 is not used, 1 is yellow, 2 is green
}

impl Scorer<'_> {
    /**
     * score given a word
     */
    fn score(word: &String) {
        unimplemented!();
    }

    pub fn guess(&mut self, hint: [Letter; 5]) {
        self.hints.push(hint);
    }
}

impl std::fmt::Display for Scorer<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = String::new();
        for hint in &self.hints {
            let word = hint
                .iter()
                .map(|l| l.letter.as_str())
                .collect::<Vec<_>>()
                .join("");
            let number = hint
                .iter()
                .map(|l| match &l.state {
                    State::GREEN => "2",
                    State::YELLOW => "1",
                    State::GRAY => "0",
                })
                .collect::<Vec<_>>()
                .join("");
            out.push_str(format!("{}\n{}\n\n", word, number).as_str())
        }
        write!(f, "{}", out)
    }
}
