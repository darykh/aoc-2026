use std::fs::File;

use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day03.txt") {
        let mut rows = Vec::new();
        for line in lines.map_while(Result::ok) {
            let mut positions = Vec::new();

            for (column, ch) in line.chars().enumerate() {
                if ch == '#' {
                    positions.push(column);
                }
            }
            //println!("{positions:?}");
            rows.push(positions);
        }
        println!("rows {}", rows.len());
        let first_x = rows[0][0];
        let y = 0;
        for other_y in (y + 1)..rows.len() {
            if rows[other_y].contains(&first_x) {
                let height = other_y - y;
                println!("Line {height} also contains a tree at index {first_x}");
            }
        }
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
