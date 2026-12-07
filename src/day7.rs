use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader, Error};
use crate::day7::Instruction::{Between, From};

#[derive(Clone)]
pub struct Position {
    code: String,
    x: isize,
    y: isize,
}
pub enum Instruction {
    At(AtStruct),
    From(FromStruct),
    Between(BetweenStruct),
    Aligned(AlignedStruct),
}
pub struct AlignedStruct {
    elements: Vec<String>
}
pub struct AtStruct {
    x: isize,
    y: isize,
    target: String,
}

pub struct FromStruct {
    origin: String,
    x: isize,
    y: isize,
    target: String,
}

pub struct BetweenStruct {
    origin_1: String,
    origin_2: String,
    target: String,
}

impl Instruction {
    fn apply(&self, known_positions: &HashMap<String, Position>) -> Option<Position> {
        match self {
            Instruction::At(at) => Some(Position {
                x: at.x,
                y: at.y,
                code: at.target.to_string(),
            }),
            From(from) => {
                let origin = known_positions.get(from.origin.as_str());
                let target = known_positions.get(from.target.as_str());
                match (origin, target) {
                    (Some(origin), None) => Some(Position {
                        x: origin.x + from.x,
                        y: origin.y + from.y,
                        code: from.target.to_string(),
                    }),
                    (None, Some(target)) => Some(Position {
                        x: target.x - from.x,
                        y: target.y - from.y,
                        code: from.origin.to_string(),
                    }),
                    (_, _) => None,
                }
            }

            Between(between) => {
                let origin_1 = known_positions.get(between.origin_1.as_str());
                let origin_2 = known_positions.get(between.origin_2.as_str());
                let target = known_positions.get(between.target.as_str());
                match (origin_1, origin_2, target) {
                    (Some(origin_1), Some(origin_2), None) => Some(Position {
                        x: (origin_1.x + origin_2.x) / 2,
                        y: (origin_1.y + origin_2.y) / 2,
                        code: between.target.to_string(),
                    }),
                    (Some(origin), None, Some(target)) => Some(Position {
                        x: (target.x * 2) - origin.x,
                        y: (target.y * 2) - origin.y,
                        code: between.origin_2.to_string(),
                    }),
                    (None, Some(origin), Some(target)) => Some(Position {
                        x: (target.x * 2) - origin.x,
                        y: (target.y * 2) - origin.y,
                        code: between.origin_1.to_string(),
                    }),
                    (_, _, _) => None,
                }
            }
            Instruction::Aligned(_) => {
                todo!()

            }
        }
    }
}

fn parse_inputs(path: &str) -> Result<Vec<Instruction>, Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(reader
        .lines()
        .map(|l| l.unwrap())
        .map(|x| {
            if x.contains("at") {
                parse_at(&x)
            } else if x.contains("from") {
                parse_from(&x)
            } else if x.contains("between") {
                parse_between(&x)
            } else {
                panic!("Unknown instruction {}", x)
            }
        })
        .collect())
}

fn parse_from(x: &str) -> Instruction {
    let splitted: Vec<&str> = x.split_whitespace().collect();
    let coord = splitted.get(2).unwrap().split(',').collect::<Vec<&str>>();
    Instruction::From(FromStruct {
        origin: splitted.get(4).unwrap().to_string(),
        target: splitted.first().unwrap().to_string(),
        x: coord.first().unwrap().parse().unwrap(),
        y: coord.get(1).unwrap().parse().unwrap(),
    })
}
fn parse_between(x: &str) -> Instruction {
    let splitted: Vec<&str> = x.split_whitespace().collect();
    Instruction::Between(BetweenStruct {
        origin_1: splitted.get(3).unwrap().to_string(),
        origin_2: splitted.get(5).unwrap().to_string(),
        target: splitted.first().unwrap().to_string(),
    })
}
fn parse_at(x: &str) -> Instruction {
    let splitted: Vec<&str> = x.split_whitespace().collect();
    let coord = splitted.get(3).unwrap().split(',').collect::<Vec<&str>>();
    Instruction::At(AtStruct {
        target: splitted.first().unwrap().to_string(),
        x: coord.first().unwrap().parse().unwrap(),
        y: coord.get(1).unwrap().parse().unwrap(),
    })
}

pub fn execute() -> Result<(), Error> {
    let path = "ressources/day7";

    let mut operators = parse_inputs(path)?;

    let mut known_position: HashMap<String, Position> = HashMap::new();

    let target = "SHOVEL";
    let found = find_target(&operators, &mut known_position, target);
    let result = found.unwrap();

    println!("result part 1 : {},{}", result.x, result.y);
    find_new_rules(&mut operators);


    let target = "X";
    let found = find_target(&operators, &mut known_position, target);
    let result = found.unwrap();

    println!("result part 2 : {},{}", result.x, result.y);

    Ok(())
}

fn find_target(
    operators: &Vec<Instruction>,
    known_position: &mut HashMap<String, Position>,
    target: &str,
) -> Option<Position> {
    let mut found = known_position.get(&target.to_string()).cloned();
    let mut last_known_positions = known_position.len();
    while found.is_none() {
        for operator in operators {
            let result = operator.apply(known_position);
            match result {
                None => {}
                Some(position) => {
                    if position.code == target {
                        found = Some(position);
                        break;
                    } else {
                        known_position.insert(position.code.clone(), position.clone());
                    }
                }
            }
        }
        if last_known_positions != known_position.len() {
            println!("position connues: {}", last_known_positions);
            last_known_positions = known_position.len();
        } else {
            break;
        }
    }
    found
}

fn find_new_rules(instructions: &mut Vec<Instruction>){

    //sans ces nouvelles règles, 298 positions trouvée
    let mut to_add:Vec<Instruction> = Vec::new();
    for instruction_1 in instructions.iter() {
        for instruction_2 in instructions.iter() {
            match (instruction_1, instruction_2) {
                (Between(BetweenStruct { origin_1: a_1, target: b_1, origin_2: c_1 }),
                    Between(BetweenStruct { origin_1: a_2, target: b_2, origin_2: c_2 })) => {
                    // si deux between ont deux points identiques, le troisième est aussi identique
                    // 1/ => 330 position connues
                    if a_1 == a_2 && b_1 == b_2 {
                        to_add.push(From(FromStruct{ origin: c_1.to_string(), x: 0, y: 0, target: c_2.to_string(), }));
                    }else if a_1 == a_2 && c_1 == c_2 {
                        to_add.push(From(FromStruct{ origin: b_1.to_string(), x: 0, y: 0, target: b_2.to_string(), }));
                    }else if b_1 == b_2 && c_1 == c_2 {
                        to_add.push(From(FromStruct{ origin: a_1.to_string(), x: 0, y: 0, target: a_2.to_string(), }));
                    }

                }//2 valeurs en commun
                (Between(BetweenStruct { origin_1: a_1, target: b_1, origin_2: c_1 })
                    ,From(FromStruct{ origin:a_2, target: b_2, x, y })) => {
                    // si un between a deux de ses points liés par un from, le troisième peut être lié aussi
                    // 2/ => toujours 330 :(
                    if a_1 == a_2 && b_1 == b_2 {
                        to_add.push(From(FromStruct { origin: b_1.to_string(), x: *x, y: *y, target: c_1.to_string(), }));
                    } else if b_1 == a_2 && c_1 == b_2 {
                        to_add.push(From(FromStruct { origin: a_1.to_string(), x: *x, y: *y, target: b_1.to_string(), }));
                    } else if a_1 == a_2 && c_1 == b_2 {
                        to_add.push(From(FromStruct { origin: a_1.to_string(), x: x/2, y: y/2, target: b_1.to_string(), }));
                    }
                }
                (_, _) => {}
            }

        }
    }

    instructions.append(&mut to_add);
}