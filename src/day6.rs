use std::cell::{RefCell};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Error};
use std::rc::Rc;

#[derive(Debug)]
pub struct Light {
    number: usize,
    outside: bool,
    neighbours: HashSet<Neighbour>,
}
impl Light {
    pub fn new(number: usize) -> Light {
        Light {
            number,
            neighbours: HashSet::new(),
            outside: false,
        }
    }
}
impl Hash for Light {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.number.hash(state);
    }
}

impl PartialEq<Self> for Light {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}
impl Eq for Light {}

#[derive(Debug)]
pub struct Neighbour {
    number: usize,
    n_ref: Rc<RefCell<Light>>,
}
impl Hash for Neighbour {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.number.hash(state);
    }
}
impl PartialEq<Self> for Neighbour {
    fn eq(&self, other: &Self) -> bool {
        self.number == other.number
    }
}
impl Eq for Neighbour {}
impl Clone for Neighbour {
    fn clone(&self) -> Self {
        Neighbour {
            number: self.number,
            n_ref: self.n_ref.clone(),
        }
    }
}

fn parse_inputs(reader: BufReader<File>) -> Result<HashMap<usize, Rc<RefCell<Light>>>, Error> {
    let mut field: HashMap<usize, Rc<RefCell<Light>>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let splitted = line.split("-").collect::<Vec<&str>>();
        let number = splitted[0].parse::<usize>().unwrap();
        let linked = splitted[1]
            .split(",")
            .map(|x| x.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();

        //récupération et (création le cas échéant) des noeuds
        // pour la lumière principale de la ligne
        let rc_light = Neighbour {
            number,
            n_ref: field
                .entry(number)
                .or_insert(Rc::new(RefCell::new(Light::new(number))))
                .clone(),
        };

        let mut rc_neighbour_map: HashSet<Neighbour> = HashSet::new();
        // pour chacune des lumières liées
        for linked in linked {
            let entry = field
                .entry(linked)
                .or_insert(Rc::new(RefCell::new(Light::new(linked))));
            rc_neighbour_map.insert(Neighbour {
                number: linked,
                n_ref: entry.clone(),
            });
        }

        // puis dans les autres lumières
        for linked in rc_neighbour_map.clone() {
            field.entry(linked.number).and_modify(|old_set| {
                old_set.borrow_mut().neighbours.insert(rc_light.clone());
            });
        }

        // ajout des liens dans l'entrée de la lumière principale
        field
            .entry(number)
            .and_modify(|old_set| old_set.borrow_mut().neighbours.extend(rc_neighbour_map));
    }
    Ok(field)
}

pub fn execute() -> Result<(), Error> {
    unsafe {
        let path = "ressources/day6";

        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let field = parse_inputs(reader)?;


        // coins = trouver les coins (voisins = 2)
        // les marquer deprecated
        // trouver les voisins non deprecated des coins
        // s'il y en a 1, victory, sinon ces voisins deviennent des coins

        let mut corners = field.values()

            .filter(|light| { light.borrow().neighbours.len() == 2 })
            .map(|light| {
                light.borrow_mut().outside = true;
                light.as_ptr()
            })
            .collect::<HashSet<*mut Light>>();

        while corners.len() > 1 {
            let mut new_corners = HashSet::new();
            for light in corners {
                new_corners.extend((*light).neighbours.iter().filter(|neighbour| { !neighbour.n_ref.borrow().outside })
                    .map(|neighbour| { neighbour.n_ref.clone().as_ptr() })
                    .collect::<HashSet<*mut Light>>()
                );
            }
            new_corners.iter().for_each(|&light| { (*light).outside = true; });

            corners = new_corners;
        }

        println!(
            "result part 1 : {}", (*(*(corners.iter().next().unwrap()))).number);
    }


    Ok(())
}
