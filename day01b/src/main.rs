use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let mut ids = HashMap::new();
    if let Ok(lines) = read_input("input.txt") {
        for line in lines.map_while(Result::ok) {
            let id = line.parse::<i32>().unwrap();
            ids.entry(id).and_modify(|count| *count += 1).or_insert(1);
        }
    }

    let mut pairs = ids.iter().collect::<Vec<_>>();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    let length = pairs.len();
    println!(
        "Product of the 3 least common IDs: {}",
        pairs[length - 1].0
            * pairs[length - 2].0
            * pairs[length - 3].0
    );
}

fn read_input<P>(file_path: P) -> io::Result<io::Lines<io::BufReader<File>>> where P: AsRef<Path>, {
    let file = File::open(file_path).expect("could not find/open input file");
    Ok(io::BufReader::new(file).lines())
}
