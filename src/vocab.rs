use std::fs::File;
use std::io::Read;

#[derive(Default)]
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
