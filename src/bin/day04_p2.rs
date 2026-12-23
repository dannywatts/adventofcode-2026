use std::{cmp, env, fs::File, io::Read, path::Path};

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

        contents = contents
            .chars()
            .filter(|&c| c != '\n' && c != '\r')
            .collect();
        
        let mut num_instructions: usize = 0;
        for line in contents.lines() {
            'chunk_size: for i in 1..=line.len() {
                let mut reference: String = String::from(&line[..i]);
                let mut repeats: bool = true;
                for j in 0..line.len() / i {
                    if !are_chunks_equal(&mut reference, &line[j * i..(j + 1) * i]) {
                        repeats = false;
                    }
                }
                if line.len() % i != 0 {
                    if !are_chunks_equal(&mut reference, &line[line.len() - line.len() % i..]) {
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

fn are_chunks_equal(chunk1: &mut String, chunk2: &str) -> bool {
    let mut equal: bool = true;
    for i in 0..cmp::min(chunk1.len(), chunk2.len()) {
        // 1) ? ? => true
        // 2) x ? => true
        // 3) ? x => true, chunk1 = x
        // 4) x x => normal comparison
        if &chunk1[i..i + 1] != "?" && &chunk2[i..i + 1] != "?" && chunk1[i..i + 1] != chunk2[i..i + 1] {
            equal = false;
            break;
        } else if &chunk1[i..i + 1] == "?" && &chunk2[i..i + 1] != "?" {
            // assign current char of chunk2 to current position in chunk1
            *chunk1 = chunk1[..i].to_string() + &chunk2[i..i + 1] + &chunk1[i + 1..];
        }
    }
    return equal;
}