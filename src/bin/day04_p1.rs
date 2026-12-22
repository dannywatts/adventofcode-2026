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
        
        for line in contents.lines() {
            for i in 1..=line.len() {
                let mut chunks: Vec<&str> = Vec::new();
                for j in 0..line.len() / i {
                    chunks.push(&line[j * i..(j + 1) * i]);
                }
                if line.len() % i != 0 {
                    chunks.push(&line[line.len() - line.len() % i..]);
                }
                println!("{:?}", chunks);
            }
        }
    }
}