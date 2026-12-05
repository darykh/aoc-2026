use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    // File hosts.txt must exist in the current path
    if let Ok(lines) = read_lines("inputs/day04.txt") {
        let mut total_instructions = 0;
        let mut single_line : String = "".to_string();
        for line in lines.map_while(Result::ok) {
            single_line = single_line.to_string() + &line;
            total_instructions += search_pattern(&line);        
        }
        println!("Part 1: {total_instructions}");
        println!("Part 2: {:?}", search_pattern(&single_line))
    }
}

fn search_pattern(barcode: &str) -> usize {
    let mut result = 0; 
    for i in 1..=barcode.len() {
        if fits(barcode, i) {
            result = i;
            break
        }
    }
    return result
}

fn fits(barcode: &str, k: usize) -> bool {
    let mut slots: Vec<Option<char>> = vec![None; k];
    for (index, color) in barcode.chars().enumerate() {
        if color == '?' {
            continue;
        }
        let slot_index = index % k;

        match slots[slot_index] {
            None => slots[slot_index] = Some(color),
            Some(previous) if previous == color => continue,
            Some(_) => return false,
        }
    }
    //println!("pattern: {:?}", slots);
    true
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
