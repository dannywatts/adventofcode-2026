use std::{env, fs::File, io::Read, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Please specify one input file as an argument.");
    } else {
        let path: &Path = Path::new(&args[1]);
        let mut file: File = match File::open(&path) {
            Err(why) => panic!("Couldn't open {}: {}", path.display(), why),
            Ok(file) => file,
        };
        let mut contents: String = String::new();
        match file.read_to_string(&mut contents) {
            Err(why) => panic!("Couldn't read {}: {}", path.display(), why),
            Ok(_) => (),
        };
        let mut forest: Vec<Vec<bool>> = Vec::new();
        forest.push(Vec::new());
        for c in contents.chars() {
            if c == '#' {
                forest.last_mut().unwrap().push(true);
            } else if c == '.' {
                forest.last_mut().unwrap().push(false);
            } else if c == '\n' {
                forest.push(Vec::new());
            } else {
                panic!("Unexpected character in input file");
            }
        }
        if forest.last().unwrap().len() == 0 {
            forest.remove(forest.len() - 1);
        }
        let mut num_squares: i32 = 0;
        for i in 0..forest.len() {
            for j in 0..forest.get(i).unwrap().len() {
                if *forest.get(i).unwrap().get(j).unwrap() {
                    // Found top left
                    for k in j + 1..forest.get(i).unwrap().len() {
                        if *forest.get(i).unwrap().get(k).unwrap() {
                            // Found top right
                            // From here, since we know the side length, we can
                            // use it to query the remaining points.
                            match forest.get(i + k - j) {
                                None => (),
                                Some(row) => {
                                    if *row.get(j).unwrap() && *row.get(k).unwrap() {
                                        // Found square
                                        num_squares += 1;
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
        println!("{}", num_squares);
    }
}