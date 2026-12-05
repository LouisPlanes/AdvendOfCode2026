use std::collections::HashSet;
use std::fs;
use std::io::Error;

pub enum Operator {
    Replace(char, char),
    Divide(usize),
    Octal,
    Multiply(usize),
    Backspace,
    Append(char),
}

impl Operator {
    fn apply(&self, input: usize) -> usize {
        match self {
            Operator::Replace(original, replacement) => input
                .to_string()
                .replace(
                    original.to_string().as_str(),
                    replacement.to_string().as_str(),
                )
                .parse::<usize>()
                .unwrap(),
            Operator::Divide(divider) => input / divider,
            Operator::Octal => format!("{input:o}").parse::<usize>().unwrap(),
            Operator::Multiply(factor) => input * factor,
            Operator::Backspace => {
                let mut tmp = input.to_string();
                tmp.pop();
                if tmp == "" {
                    return 0;
                }
                tmp.parse::<usize>().unwrap()
            }
            Operator::Append(new_char) => {
                format!("{}{}", input, new_char).parse::<usize>().unwrap()
            }
        }
    }
}

fn parse_inputs(inputs: &str) -> Vec<Operator> {
    inputs
        .split(" ")
        .map(|x| x.trim().trim_matches(&['[', ']']))
        .map(|x| {
            if x.contains("->") {
                Operator::Replace(x.chars().nth(0).unwrap(), x.chars().nth(3).unwrap())
            } else if x.contains("/") {
                Operator::Divide(x.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
            } else if x.contains("oct") {
                Operator::Octal
            } else if x.contains("*") {
                Operator::Multiply(x.chars().nth(1).unwrap().to_digit(10).unwrap() as usize)
            } else if x.contains("bksp") {
                Operator::Backspace
            } else {
                Operator::Append(x.chars().nth(0).unwrap())
            }
        })
        .collect()
}

pub fn execute() -> Result<(), Error> {
    let path = "ressources/day5";

    let operators = parse_inputs(fs::read_to_string(path)?.as_str());
    let mut reachable = HashSet::new();

    let init = 0;
    reachable.insert(init);
    for operator in &operators {
        let applied_once = operator.apply(init);
        reachable.insert(applied_once);
        for operator in &operators {
            let applied_twice = operator.apply(applied_once);
            reachable.insert(applied_twice);
            for operator in &operators {
                let applied_trice = operator.apply(applied_twice);
                reachable.insert(applied_trice);
            }
        }
    }

    let result: usize = reachable.iter().sum();

    println!("result part 1 : {}", result);

    let reachable = recursive_search(HashSet::new(), &operators, 0);
    let result: usize = reachable.iter().sum();

    println!("result part 2 : {}", result);

    Ok(())
}

fn recursive_search(
    mut reachable: HashSet<usize>,
    operators: &Vec<Operator>,
    last_value: usize,
) -> HashSet<usize> {
    let mut newly_found = HashSet::new();
    for operator in operators {
        let applied = operator.apply(last_value);
        if applied >= 10000 {
            continue;
        }
        let is_new = reachable.insert(applied);
        if is_new {
            newly_found.insert(applied);
        }
    }

    for new_value in newly_found {
        reachable = recursive_search(reachable, operators, new_value);
    }
    reachable
}
