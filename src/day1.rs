use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Error};

pub fn execute() -> Result<(), Error> {


    let file = File::open("ressources/day1")?;

    let reader = BufReader::new(file);
    let mut count: HashMap<usize, usize> = HashMap::new();


    for line in reader.lines() {
        match line {
            Ok(line) => {
                *count.entry(line.trim().parse().unwrap()).or_insert(1) += 1 ;
            }
            Err(err) => {
                println!("error : {}", err);
                break;
            }
        }
    }
    let mut list = count.iter().collect::<Vec<(&usize, &usize)>>();

    list.sort_by(|a, b| b.1.cmp(a.1));

    let mut total_part_1 = 1;
    for entry in &list[0..3] {
        total_part_1 *= entry.0;
    }
    let mut total_part_2 = 1;
    for entry in &list[list.len()-3..] {
        total_part_2 *= entry.0;
    }

    println!("result part 1 : {}", total_part_1);
    println!("result part 2 : {}", total_part_2);

    Ok(())
}
