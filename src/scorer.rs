use crate::vocab::Vocab;

#[derive(Default)]
pub struct Scorer {
    _vocab: Vocab,
    hints: Vec<[u8; 5]>,
}

impl Scorer {
    /**
     * score given a word
     */
    fn score(word: &String) {
        unimplemented!();
    }
}
