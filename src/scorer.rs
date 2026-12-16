use crate::statics::CHAR_FREQ;
use crate::vocab::{Letter, State, Vocab, Word};
use std::collections::BinaryHeap;
use std::collections::HashSet;

#[derive(Debug)]
pub struct Constraints {
    pub allowed: [u32; 5],
    pub min_count: [u8; 26],
    pub max_count: [u8; 26],
}
impl Default for Constraints {
    fn default() -> Self {
        Self {
            allowed: [(1u32 << 26) - 1; 5],
            min_count: [0; 26],
            max_count: [5; 26],
        }
    }
}

#[derive(Default, Debug)]
pub struct Scorer {
    vocab: Vocab,
    slice: BinaryHeap<Word>, // the valid words left, pulled from vocab
    hints: Constraints,      // 0 is not used, 1 is yellow, 2 is green
}

/**
 * scoring criteria ideas
 * get set of letters and score on frequencies
 * favored combinations (ch, th, etc.)
 * common words (ranked list in order)
 * derank if a word is a plural of another (tacos -> plural of taco)
 */

impl Scorer {
    pub fn new() -> Self {
        Self::with_vocab(Vocab::default())
    }
    pub fn with_vocab(vocab: Vocab) -> Scorer {
        Scorer {
            vocab: vocab,
            slice: Default::default(),
            hints: Default::default(),
        }
    }

    pub fn init_slice(&mut self) {
        self.slice = self
            .vocab
            .main_list
            .iter()
            .map(|x| Word {
                score: Self::score(x),
                word: x.clone(),
            })
            .collect();
    }

    /**
     * score given a word
     */
    fn score(word: &str) -> u32 {
        word.chars()
            .collect::<HashSet<_>>()
            .iter()
            .map(Self::char_freq)
            .sum()
    }

    fn char_freq(c: &char) -> u32 {
        CHAR_FREQ[*c as usize - 'a' as usize]
    }

    pub fn get_next(&self) -> &Word {
        return self.slice.peek().expect("there are no words left.");
    }

    /**
     * Take the hints, and invalidate words from the slice
     */
    pub fn invalidate(&mut self) {
        self.slice
            .retain(|entry| Self::is_valid(&self.hints, &entry.word));
    }

    pub fn is_valid(hints: &Constraints, word: &str) -> bool {
        let mut counts = [0u8; 26];

        for (i, c) in word.chars().enumerate() {
            let c_idx = c as usize - 'a' as usize;

            if hints.allowed[i] & (1u32 << c_idx) == 0 {
                return false;
            }

            counts[c_idx] += 1;

            if counts[c_idx] > hints.max_count[c_idx] {
                return false;
            }
        }
        for i in 0..26 {
            if counts[i] < hints.min_count[i] {
                return false;
            }
        }
        true
    }

    pub fn guess(&mut self, hint: [Letter; 5]) {
        let mut matched = [0u8; 26];
        let mut gray = [false; 26];
        for Letter {
            letter,
            state,
            index,
        } in &hint
        {
            let c_idx = (letter.as_bytes()[0] - b'a') as usize;
            let bit = 1u32 << c_idx;
            match state {
                State::GREEN => {
                    matched[c_idx] += 1;
                    self.hints.allowed[*index] &= bit;
                }
                State::YELLOW => {
                    matched[c_idx] += 1;
                    self.hints.allowed[*index] &= !bit;
                }
                State::GRAY => {
                    gray[c_idx] = true;
                    self.hints.allowed[*index] &= !bit;
                }
            }
        }
        for i in 0..26 {
            self.hints.min_count[i] = self.hints.min_count[i].max(matched[i]);
            if gray[i] {
                self.hints.max_count[i] = self.hints.max_count[i].min(matched[i]);
            }
        }
        self.invalidate();
    }
}
