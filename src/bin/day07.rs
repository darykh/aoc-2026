use std::fs::File;
use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day07.txt") {
        let mut data: HashMap<String, String> = HashMap::new();
        let mut total_lines = 0;
        let mut coord: HashMap<String, (i64, i64)> = HashMap::new();
        for line in lines.map_while(Result::ok) {
            if let Some((name, instruction)) = line.split_once(" is ") {
                data.insert(name.to_owned(), instruction.to_owned());
            }
            total_lines += 1;
        }
        println!("SHOVEL is at {:?}", calculate_coord("SHOVEL", &data, &mut coord));
        println!("X is at {:?}", calculate_coord("X", &data, &mut coord));
        println!("Total lines: {total_lines}");
    }
}
fn calculate_coord(
    key: &str,
    data: &HashMap<String, String>,
    coord: &mut HashMap<String, (i64, i64)>,
) -> Option<(i64, i64)> {
    if let Some(&point) = coord.get(key) {
        //eprintln!("{key}: cache hit -> {point:?}");
        return Some(point);
    }
    
    let Some(instruction) = data.get(key) else {
        println!("no instruction found for {key}");
        return None
    };

    //eprintln!("{key}: resolving {instruction:?}");
    
    if let Some(coordinates) = instruction.strip_prefix("at ") {
        let (x, y) = coordinates.split_once(",")?;
        let point = (x.parse::<i64>().ok()?, y.parse::<i64>().ok()?);
        //eprintln!("{key}: {instruction} | resolved base = {point:?}");
        return Some(point);
    } else if let Some(coordinates) = instruction.strip_prefix("between ") {
        if let Some((first_point, second_point)) = coordinates.split_once(" and ") {
            let first = calculate_coord(first_point, data, coord)?;
            let second = calculate_coord(second_point, data, coord)?;
            
            let sum_x = first.0 + second.0;
            let sum_y = first.1 + second.1;
            let midpoint = (sum_x / 2, sum_y / 2);
            /*eprintln!(
                "{key}: between {first_point} {first:?} and {second_point} {second:?} -> {midpoint:?}"
            );*/
            return Some(midpoint);
        }
    } else if let Some((value_x, value_to_parse)) = instruction.split_once(",") {
        if let Some((value_y, point)) = value_to_parse.split_once(" from ") {
            let point = calculate_coord(point, data, coord)?;
            //eprintln!("{key}: {instruction} | resolved base = {point:?}");
            let new_point = ((value_x.parse::<i64>().ok()? + point.0), (value_y.parse::<i64>().ok()? + point.1));
            //eprintln!("{key}: offset ({value_x}, {value_y}) -> {new_point:?}");
            return Some(new_point)
        }
    }

    return None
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
