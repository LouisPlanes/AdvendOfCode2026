use std::fs::File;
use std::io::{BufRead, BufReader, Error};

pub fn execute() -> Result<(), Error> {
    let path = "ressources/day8";

    let file = File::open(path)?;
    let mut reader = BufReader::new(file).lines();
    let seed = reader.next().unwrap()?.split_whitespace().nth(1).unwrap().to_string();
    let start = reader.next().unwrap()?.split_whitespace().nth(2).unwrap().parse::<usize>().unwrap();
    let length = reader.next().unwrap()?.split_whitespace().nth(2).unwrap().parse::<usize>().unwrap();

    let mut sequence = seed.clone();
    let mut index:usize = 1;

    while sequence.len() < length + start {
        let new_letters = &sequence[index-1.. index+index-1];
        sequence.push_str(new_letters.chars().rev().collect::<String>().as_str()) ;
        index += 1;
    }

    println!("result part 1 : {}", &sequence[start-1..start+length-1]);
    
    Ok(())
}
