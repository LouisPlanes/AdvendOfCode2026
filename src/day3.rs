use std::cmp::{min};
use std::fs::File;
use std::io::{BufRead, BufReader, Error};

pub struct Forest {
    cols: usize,
    rows: usize,
    data: Vec<Vec<Tree>>,
}

#[derive(Debug)]
pub enum Tree {
    Present,
    Absent
}
impl Forest {
    fn new_from_file(file: File) -> Result<Forest, Error> {
        let reader = BufReader::new(file);
        let mut data: Vec<Vec<Tree>> = Vec::new();
        for line in reader.lines() {
            let string = line?;
            let mut array = Vec::with_capacity(string.len());
            for char in string.chars() {
                if char == '#' {
                    array.push(Tree::Present);
                } else {
                    array.push(Tree::Absent);
                }
            }
            data.push(array);
        }

        Ok( Forest {
            cols: data.first()
                .expect("there should be at least one line")
                .len(),
            rows: data.len(),
            data,
        })
    }

    fn check_square(&self, row: usize, col: usize, size: usize, rot: usize) -> i32 {

        //println!("new treees! for inputs row {row}, col {col}, size: {size}, rot: {rot}");
        let tree1 = self.find_tree(row, col + rot);
        let tree2 = self.find_tree(row + size - rot , col);
        let tree3 = self.find_tree(row + rot,col + size);
        let tree4 = self.find_tree(row + size,col + size - rot);

        match (tree1, tree2, tree3, tree4) {
            (Tree::Present, Tree::Present, Tree::Present, Tree::Present) => 1,
            _ => 0,
        }
    }

    fn find_tree(&self, row: usize, col: usize) -> &Tree {
        //println!("coord {} {} {:?}", row, col, &self.data[row][col]);
        &self.data[row][col]
    }
}

pub fn execute() -> Result<(), Error> {

    let file = File::open("ressources/day3")?;
    let forest = Forest::new_from_file(file)?;

    let mut result1 = 0;
    let mut result2 = 0;
    for row in 0..forest.rows {
        for col in 0..forest.cols {
            let max_size = min(forest.cols - col,forest.rows - row);
            for size in 1..max_size {
                result1 += forest.check_square(row, col, size, 0);
                for rot in 0..size {
                    result2 += forest.check_square(row, col, size, rot);
                }
            }
        }
    }

    println!("result part 1 : {}", result1);
    println!("result part 2 : {}", result2);


    Ok(())
}
