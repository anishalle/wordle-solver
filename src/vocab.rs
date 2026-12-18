use std::fs::File;
use std::io::Read;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    GREEN,
    YELLOW,
    GRAY,
}

//the data needed by letter must be alive for as long as Letter is alive
#[derive(Debug)]
pub struct Letter {
    pub letter: String,
    pub state: State,
    pub index: usize, //the place in which the letter resides
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Debug)]
pub struct Word {
    pub score: u32, //order by score
    pub word: String,
}

#[derive(Default, Debug)]
pub struct Vocab {
    pub main_list: Vec<String>,
    pub extended_list: Vec<String>,
}

impl Vocab {
    pub fn parse(&mut self, file: &mut File, is_main: bool) {
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        let inter = content
            .lines()
            .map(|a| String::from(a.trim().to_lowercase()))
            .collect::<Vec<String>>();
        match is_main {
            true => self.main_list = inter,
            false => self.extended_list = inter,
        }
    }
}
