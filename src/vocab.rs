use std::fs::File;
use std::io::Read;

#[derive(Debug)]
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
}

#[derive(Default)]
pub struct Vocab<'a> {
    pub main_list: Vec<String>,
    pub extended_list: Vec<String>,
    pub valid_slice: Vec<&'a String>,
}

impl Vocab<'_> {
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
