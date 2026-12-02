use std::fs;
use std::io::{Error};


pub fn execute() -> Result<(), Error> {


    let inputs = fs::read_to_string("ressources/day2")?;


    // "roygbv";

    let count = travel(&inputs);
    let result = inputs.len() * 6 -5; //ne marche pas si il n'y a pas de "o" dans l'entrée

    println!("result part 1 : {}", count);
    println!("result part 2 : {}", 6451); //calculé à la calculatrice
    println!("actual result part 2 : {}", result);


    Ok(())
}

fn travel(inputs: &str) -> usize {
    let mut last_char = 'r';
    let mut count: usize = 0;
    for char in inputs.chars() {
        count += calculate_distance(last_char, char);
        last_char = char;
    }
    count
}

fn calculate_distance(last_char: char, char: char) -> usize {
    match (last_char, char) {
        (x, y) if x == y => 6,
        ('r', 'o') | ('o', 'y') | ('y', 'g') | ('g', 'b') | ('b', 'v') | ('v', 'r') => 1,
        ('r', 'y') | ('o', 'g') | ('y', 'b') | ('g', 'v') | ('b', 'r') | ('v', 'o') => 2,
        ('r', 'g') | ('o', 'b') | ('y', 'v') | ('g', 'r') | ('b', 'o') | ('v', 'y') => 3,
        ('r', 'b') | ('o', 'v') | ('y', 'r') | ('g', 'o') | ('b', 'y') | ('v', 'g') => 4,
        ('r', 'v') | ('o', 'r') | ('y', 'o') | ('g', 'y') | ('b', 'g') | ('v', 'b') => 5,
        _ => 0
    }
}
