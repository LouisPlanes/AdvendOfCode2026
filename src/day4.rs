use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader, Error};



pub fn execute() -> Result<(), Error> {
    let path = "ressources/day4";
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut result = 0;

    for line in reader.lines() {
        let string: Vec<char> = line?.chars().collect();

        for size in 1..=string.len() {
            if check_size(&string, size){
                result += size;
                break
            };
        }
    }

    println!("result part 1 : {}", result);

    let input_part2 = fs::read_to_string(path)?.chars().filter(|c| *c != '\n').collect::<Vec<char>>();
    for size in 1..=input_part2.len() {
        if check_size(&input_part2, size){
            println!("result part 2 : {}", size);
            break
        };
    }



    Ok(())
}

fn check_size(string: &Vec<char>, size: usize) -> bool {
    let mut sequence = vec!['?'; size];

    for repeat in 0.. {
        for j in 0..size {
            let index = j + repeat * size;
            if index >= string.len() {return true}
            match (sequence[j], string[index]) {
                (_, '?') => continue,
                ('?', new) => sequence[j] = new,
                (old, new) if old != new => return false,
                _ => continue,
            }
        }
    };
    true
}
