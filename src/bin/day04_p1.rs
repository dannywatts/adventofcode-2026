use core::num;
use std::{env, fs::File, io::Read, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Please specify one input file.");
    } else {
        let path: &Path = Path::new(&args[1]);

        let mut file: File = match File::open(path) {
            Err(why) => panic!("Couldn't open {}: {}", path.display(), why),
            Ok(file) => file,
        };

        let mut contents: String = String::new();
        match file.read_to_string(&mut contents) {
            Err(why) => panic!("Couldn't read {}: {}", path.display(), why),
            Ok(_) => (),
        }
        
        let mut num_instructions: usize = 0;
        for line in contents.lines() {
            'chunk_size: for i in 1..=line.len() {
                let reference: &str = &line[..i];
                let mut repeats: bool = true;
                for j in 0..line.len() / i {
                    if &line[j * i..(j + 1) * i] != reference {
                        repeats = false;
                    }
                }
                if line.len() % i != 0 {
                    if &line[line.len() - line.len() % i..] != &reference[..line.len() % i] {
                        repeats = false;
                    }
                }
                if repeats {
                    num_instructions += i;
                    break 'chunk_size;
                }
            }
        }
        println!("{}", num_instructions);
    }
}