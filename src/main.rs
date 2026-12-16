use wordle_solver::scorer;
use wordle_solver::vocab;

use std::fs::File;
use std::io;

fn main() {
    let mut v = vocab::Vocab::default();
    let mut main_list = File::open("wardle.txt").unwrap();
    let mut extended_list = File::open("scrabble.txt").unwrap();
    v.parse(&mut main_list, true);
    v.parse(&mut extended_list, false);

    let mut scorer = scorer::Scorer::default();
    //get guess for now
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    println!("{}", &input);

    let mut x: Vec<vocab::Letter> = Vec::new();
    for letter in input.split(" ") {
        let mut chars = letter.chars();
        let l = vocab::Letter {
            letter: String::from(chars.next().unwrap()),
            state: match chars.next().unwrap() {
                '0' => vocab::State::GRAY,
                '1' => vocab::State::YELLOW,
                '2' => vocab::State::GREEN,
                _ => panic!("only 0 1 or 2 in guesses"),
            },
        };
        x.push(l);
    }
    scorer.guess(x.try_into().expect("only Letters of size 5"));
    println!("{scorer}");

    //now that we have guesses, we need to score our possible responses
    //testing shit
    for x in &v.main_list {
        v.valid_slice.push(x);
    }
}
