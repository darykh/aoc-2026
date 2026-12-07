use std::fs::File;
use std::collections::HashMap;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day07.txt") {
        let mut data: HashMap<String, String> = HashMap::new();
        let mut coord: HashMap<String, (i64, i64)> = HashMap::new();
        let mut total_lines = 0;

        for line in lines.map_while(Result::ok) {
            if let Some((name, instruction)) = line.split_once(" is ") {
                data.insert(name.to_owned(), instruction.to_owned());
            }
            total_lines += 1;
        }
        calculate_shovel_coord("SHOVEL", &data);

        println!("Total lines: {total_lines}");
        println!("Shovel : {:?}", data.get("SHOVEL").unwrap());
    }
}

fn calculate_shovel_coord(key: &str, data: &HashMap<String, String>){
    let mut coord: HashMap<String, (i64, i64)> = HashMap::new();
    match Some((name, instruction)){
        data.get(key).unwrap().split_once(" between ") -> println!("Hop {:?}", instruction),
        data.get(key).unwrap().split_once(" at ") -> println!("Hip {:?}", instruction),
        Some(_) => println!("Not found"),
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
