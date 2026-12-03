use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day03.txt") {
        let mut rows: Vec<HashSet<usize>> = Vec::new();
        for line in lines.map_while(Result::ok) {
            let positions: HashSet<usize> = line
                .chars()
                .enumerate()
                .filter_map(|(column, ch)| if ch == '#' { Some(column) } else { None })
                .collect();

            //println!("{positions:?}");
            rows.push(positions);
        }

        let mut squares = 0;

        for (first_y, row) in rows.iter().enumerate() {
            let cols: Vec<&usize> = row.iter().collect();
            for i in 0..cols.len() {
                for j in (i + 1)..cols.len() {
                    let left_x = *cols[i].min(cols[j]);
                    let right_x = *cols[i].max(cols[j]);
                    let side_length = right_x - left_x;
                    let second_y = first_y + side_length;

                    if second_y < rows.len()
                        && rows[second_y].contains(&left_x)
                        && rows[second_y].contains(&right_x)
                    {
                        squares += 1;
                    }
                }
            }
        }
        println!("Total squares: {squares}");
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
