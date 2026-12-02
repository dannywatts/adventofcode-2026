use std::collections::*;
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

fn main() {
    /* 1. Read input file. (Bonus: Take filename as parameter.)
     * 2. Parse through input file line by line and tally each ID's occurences
     *    using the Rust equivalent of a map in Java or a dictionary in Python.
     * 3. Starting with the first tally as the largest, iterate through each
     *    unique ID's tally and compare it to the current largest. If the ID's
     *    tally is larger than the current largest, replace it with the new ID's
     *    tally and save the new most common ID.
     * 4. Output the most common ID. */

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
        }
        let mut tallies: HashMap<&str, i32> = HashMap::new();
        let mut i: usize = 0;
        while contents[i..].find('\n') != None {
            match tallies.get(&contents[i..i + contents[i..].find('\n').unwrap()]) {
                None => tallies.insert(&contents[i..i + contents[i..].find('\n').unwrap()], 1),
                Some(_) => tallies.insert(&contents[i..i + contents[i..].find('\n').unwrap()], tallies.get(&contents[i..i + contents[i..].find('\n').unwrap()]).unwrap() + 1),
            };
            i += contents[i..].find('\n').unwrap() + 1;
        }
        if contents.len() - i > 0 {
            match tallies.get(&contents[i..]) {
                None => tallies.insert(&contents[i..], 1),
                Some(_) => tallies.insert(&contents[i..], tallies.get(&contents[i..]).unwrap() + 1),
            };
        }
        let mut tallies: Vec<(&str, i32)> = tallies.into_iter().collect();
        tallies.sort_by(|a, b| b.1.cmp(&a.1));
        let ids_by_frequency_descending: Vec<&str> = tallies.into_iter().map(|(name, _)| name).collect();
        let mut product_most_common: i32 = 1;
        for i in 0..3 {
            product_most_common *= ids_by_frequency_descending[i].parse::<i32>().unwrap();
        }
        println!("{}", product_most_common);
        let mut product_least_common: i32 = 1;
        for i in ids_by_frequency_descending.len() - 3..ids_by_frequency_descending.len() {
            product_least_common *= ids_by_frequency_descending[i].parse::<i32>().unwrap();
        }
        println!("{}", product_least_common);
    }
}