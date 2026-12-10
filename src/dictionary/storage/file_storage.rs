
use std::{fs::File, io::{self, BufRead, BufReader}};

use super::Storage;

const FILE_PATH: &str = "./resources/words/words_alpha.txt";
pub struct FileStorage { }

impl Storage for FileStorage {
    fn load_words(&self) -> Result<Vec<String>, io::Error> {
        let mut words = Vec::new();
        let file = File::open(FILE_PATH)?;
        let mut file_reader = BufReader::new(file);

        loop {
            let mut buf = String::new();
            let size = file_reader.read_line(&mut buf).unwrap_or(0);

            if size == 0 { break }

            let trunc = 
                if let Some(i) = buf.find('\r') { 
                    i 
                }  else if let Some(i) = buf.find('\n') {
                    i
                } else { continue; };

            buf.truncate(trunc);
            words.push(buf);
        }

        Ok(words)
    }
}

impl Default for FileStorage {
    fn default() -> Self {
        FileStorage { }
    }
}