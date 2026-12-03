use std::{env, fs::File, io::Read, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Please specify one input file as an argument.");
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
        };
        if &contents[contents.len() - 1..] == "\n" {
            contents = contents[..contents.len() - 1].to_string();
        }
        let mut distance_travelled: usize = 0;
        let waypoint_pattern: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
        for c in contents.chars() {
            distance_travelled += 1;
            while waypoint_pattern[distance_travelled % 6] != c {
                distance_travelled += 1;
            }
        }
        println!("{}", distance_travelled);
    }
}