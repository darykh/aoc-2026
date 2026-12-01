use std::fs::File;

use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day01.txt") {
        let mut views: HashMap<String, usize> = HashMap::new();
        let mut total_lines = 0;

        for line in lines.map_while(Result::ok) {
            *views.entry(line.to_owned()).or_insert(0) += 1;
            total_lines += 1;
        }

        println!("Total lines: {total_lines}");
        let mut v: Vec<_> = views.into_iter().collect();
        v.sort_by(|x, y| y.1.cmp(&x.1));
        let res = (v[0].0).parse::<i32>().unwrap()
            * (v[1].0).parse::<i32>().unwrap()
            * (v[2].0).parse::<i32>().unwrap();
        println!("Part one result : {}", res);

        v.reverse();
        let res2 = (v[0].0).parse::<i32>().unwrap()
            * (v[1].0).parse::<i32>().unwrap()
            * (v[2].0).parse::<i32>().unwrap();
        println!("Part two result : {}", res2);
    }
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
