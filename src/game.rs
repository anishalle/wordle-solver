use crate::vocab::{State, Vocab};

struct BoardState<'a> {
    words: [usize; 6],
    valid: Vec<usize>,
    clues: Vec<[State; 5]>,
    vocab: &'a Vocab,
}

impl BoardState<'_> {
    //run for depth of 6 for normal wordle
    fn minimax(&self, depth: u8, maximizing: bool) -> bool {
        if depth == 0 || self.terminal() {
            return self.won();
        }
        if maximizing { true } else { false }
    }
    fn valid_words(&self) -> impl Iterator {
        return self
            .vocab
            .main_list
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.words.contains(i));
    }
    fn valid_clues(&mut self) {
        self.vocab
            .main_list
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.words.contains(i));
    }
    fn terminal(&self) -> bool {
        return self.clues.len() >= 6
            || self
                .clues
                .last()
                .is_some_and(|x| x.iter().all(|&x| x == State::GREEN));
    }
    fn won(&self) -> bool {
        self.clues
            .last()
            .is_some_and(|x| x.iter().all(|&x| x == State::GREEN))
    }
}
