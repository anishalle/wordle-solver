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

    let mut scorer = scorer::Scorer::with_vocab(v);
    scorer.init_slice();

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let mut x: Vec<vocab::Letter> = Vec::new();
        for (i, letter) in input.split(" ").enumerate() {
            let mut chars = letter.chars();
            let l = vocab::Letter {
                letter: String::from(chars.next().unwrap()),
                state: match chars.next().unwrap() {
                    '0' => vocab::State::GRAY,
                    '1' => vocab::State::YELLOW,
                    '2' => vocab::State::GREEN,
                    _ => panic!("only 0 1 or 2 in guesses"),
                },
                index: i,
            };
            x.push(l);
        }
        scorer.guess(x.try_into().expect("only Letters of size 5"));
        println!("{:?}", scorer.get_next());
    }

    //now that we have guesses, we need to score our possible responses
}
