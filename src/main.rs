use wordle_solver::scorer;
use wordle_solver::vocab;

use std::fs::File;

fn main() {
    let mut v = vocab::Vocab::default();
    let mut main_list = File::open("wardle.txt").unwrap();
    let mut extended_list = File::open("scrabble.txt").unwrap();
    v.parse(&mut main_list, true);
    v.parse(&mut extended_list, false);

    let _scorer = scorer::Scorer::default();
}
