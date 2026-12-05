use std::{collections::HashMap};

fn main() {
    let waypoints: Vec<char> = "roygbv".chars().collect();
    let mut program: Vec<char> = std::env::args().last().unwrap().chars().collect();
    let mut indices = HashMap::new();
    for i in 0..waypoints.len(){
        indices.insert(waypoints[i], i);
    }

    let mut part_1 = 0;
    let mut actual: usize = 0;

    for c in &program {
        part_1 += get_distance(&indices, &actual, &c);
        actual = indices[&c];
    }

    let mut part_2 = 0;
    actual = 0;

    while program.len() > 0{
        let (next_pos,best_distance,index) = rearrange(&mut program, &indices, &actual, &waypoints);
        actual = next_pos;
        part_2 += best_distance;
        program.remove(index);
    }
    
    println!("{}", part_1);
    println!("{}", part_2);
}

fn get_distance(indices:&HashMap<char,usize>, actual:&usize, c:&char) -> i32{
    if indices[&c] <= *actual{
        return (6 - *actual + indices[&c]) as i32
    }
    (indices[&c] - *actual) as i32
}

fn rearrange(program: &mut Vec<char>, indices: &HashMap<char, usize>, actual: &usize, waypoints: &Vec<char>) -> (usize,i32,usize) {
    let mut candidate = 6;
    let mut index: usize = 6;
    let mut best  = 0;
    for i in 0..program.len(){
        let distance = get_distance(&indices, &actual, &program[i]);
        if best < distance { 
            best = distance;
            candidate = indices[&program[i]];
            index = i;
        }

        if best == 6{
            break;
        }

    }
    return (candidate,best,index)
}