use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day02.txt") {
        for line in lines.map_while(Result::ok) {
            let colours = line.chars();
            let mut distance = 0;
            let mut previous = 'r';
                for current in colours {
                    distance += calculate_movement(find_position(previous), find_position(current));
                    previous = current;
                }
            println!("Total distance : {}", distance);
        }
    }
}

fn find_position(position_to_find: char) -> Option<usize> {
    let pattern = "roygbv";
    pattern.chars().position(|x| x == position_to_find)
}

fn calculate_movement(
    actual_position_in_pattern: Option<usize>,
    next_position_in_pattern: Option<usize>,
) -> usize {
    // logic distance = abs(actual_position - next_position)

    if actual_position_in_pattern == next_position_in_pattern {
        return 6
    }

    if actual_position_in_pattern.unwrap() > next_position_in_pattern.unwrap() {
        5 - actual_position_in_pattern.unwrap() + next_position_in_pattern.unwrap() + 1
    } else {
        next_position_in_pattern.unwrap() - actual_position_in_pattern.unwrap()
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
