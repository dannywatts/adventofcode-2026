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
                    // Found first point
                    // Rather than in part 1 where we looked to the right for
                    // the second point, we must scan the region to the right
                    // and below the first point for the second point in part 2.
                    for k in i..forest.len() {
                        for l in j + 1..forest.get(k).unwrap().len() {
                            if *forest.get(k).unwrap().get(l).unwrap() {
                                // Found second point
                                // We can use the row and column deltas to find
                                // the third and fourth points.
                                let row_delta: usize = k - i;
                                let column_delta: usize = l - j;
                                match forest.get(i + column_delta) {
                                    None => (),
                                    Some(third_row) => {
                                        if j >= row_delta {
                                            match third_row.get(j - row_delta) {
                                                None => (),
                                                Some (third_tree) => {
                                                    if *third_tree {
                                                        // Found third tree
                                                        match forest.get(k + column_delta) {
                                                            None => (),
                                                            Some(fourth_row) => {
                                                                if l >= row_delta {
                                                                    match fourth_row.get(l - row_delta) {
                                                                        None => (),
                                                                        Some(fourth_tree) => {
                                                                            if *fourth_tree {
                                                                                // Found fourth tree, therefore there is a full square
                                                                                println!("first = ({}, {})", i, j);
                                                                                println!("second = ({}, {}), row_delta = {}, column_delta = {}", k, l, row_delta, column_delta);
                                                                                println!("third = ({}, {})", i + column_delta, j - row_delta);
                                                                                println!("fourth = ({}, {})", k + column_delta, l - row_delta);
                                                                                println!();
                                                                                num_squares += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                        }
                                                    }
                                                },
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }

                    // for k in j + 1..forest.get(i).unwrap().len() {
                    //     if *forest.get(i).unwrap().get(k).unwrap() {
                    //         // Found top right
                    //         // From here, since we know the side length, we can
                    //         // use it to query the remaining points.
                    //         match forest.get(i + k - j) {
                    //             None => (),
                    //             Some(row) => {
                    //                 if *row.get(j).unwrap() && *row.get(k).unwrap() {
                    //                     // Found square
                    //                     num_squares += 1;
                    //                 }
                    //             },
                    //         }
                    //     }
                    // }
                }
            }
        }
        println!("{}", num_squares);
    }
}