use std::collections::HashMap;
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
            let input = "rybryb";
            sort_program(input);
        }
    }
}

fn find_position(position_to_find: char) -> Option<usize> {
    let pattern = "roygbv";
    pattern.chars().position(|x| x == position_to_find)
}

fn sort_program(program: &str) {
    let mut map:HashMap<usize, char> = HashMap::new();
    let mut views: HashMap<char, usize> = HashMap::new();
    let pattern = "roygbv";
    let waypoints = program.chars();
    for waypoint in waypoints {
        println!("waypoint : {}", waypoint);
        println!("index : {:?}", pattern.chars().position(|x| x == waypoint).unwrap());
        *views.entry(waypoint).or_insert(0) += 1;
        map.insert(pattern.chars().position(|x| x == waypoint).unwrap(), waypoint);
    }
    println!("{}", map.len());
    for (char, &key) in map.iter() {
        println!("map {}: {:?}", char, key);
    }
    for (char, key) in views.iter() {
        println!("views {}: {:?}", char, key);
    }

    let red_occurences = (views.get(&'r')).unwrap();

    let mut distance = 0;

    if *red_occurences > 0 {
        distance = (red_occurences - 1) * 6;
    }

    for i in (1..=5).rev() {
        let mut previous = 0;
        if map.get(&i) != None {
            if *views.get(map.get(&i)).unwrap() != None {
                distance += calculate_movement(previous, find_position(map.get(&i)));
                distance += (*views.get(map.get(&i)).unwrap() - 1) * 6;
            }
            previous = find_position(map.get(&i));
        }
    }
}

fn calculate_movement(
    actual_position_in_pattern: Option<usize>,
    next_position_in_pattern: Option<usize>,
) -> usize {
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
