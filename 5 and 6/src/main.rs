use std::collections::HashMap;
use std::fs::File;
use std::io::{Error, Read};
use std::ptr::hash;

const ACCEPTED_CHARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<(), Error> {
    let instructions = read_instrunctions()?;
    let calc = calculate_movement_count(&instructions);
    println!("Movements = {}", calc);
    let max_moves = calculate_max_moves(&instructions);
    println!("Max = {}", max_moves);
    Ok(())
}

fn calculate_max_moves(p0: &String) -> i32 {
    let letters = p0.chars().collect::<Vec<char>>();
    let hash_map = letters.into_iter().fold(HashMap::<char, i32>::new(), |mut m, x| {
        *m.entry(x).or_default() += 1;
        m
    });
    let mut total = 0;
    let mut previous_position = 'r';

    for l in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if hash_map.get(&l).copied().unwrap_or(0) > 0 {
            let dist = calculate_distance(Some(previous_position), l);
            total += dist;
            total += (hash_map[&l] - 1) * 6;
            previous_position = l;
        }
    }
    total
}

fn calculate_movement_count(p0: &String) -> i32 {
    let mut movements = 0;
    let mut previous : Option<char> = Some('r');
    for c in p0.chars() {
        if !ACCEPTED_CHARS.contains(&c) {
            continue;
        }
        let moved_number = calculate_distance(previous, c);
        movements += moved_number;
        previous = Some(c);
    }
    movements
}
fn calculate_distance(previous: Option<char>, current: char) -> i32 {
    let previous_char = previous.as_ref().unwrap();

    //find index in accpted for previous
    let prev_in = ACCEPTED_CHARS.iter().position(|&x| x == *previous_char).unwrap();
    //find index for current
    let current_in = ACCEPTED_CHARS.iter().position(|&x| x == current).unwrap();

    //if current is smaller, add them
    if prev_in < current_in {
        return (current_in - prev_in) as i32
    }

    ((6 - prev_in) + current_in) as i32
}

fn read_instrunctions() -> Result<String, Error> {
    let mut file = File::open("data.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn calc_test() {
        let forward ="oygbv";
        let result = calculate_movement_count(&forward.to_string());
        assert_eq!(5, result);
    }

    #[test]
    fn calc_test_2() {
        let forward ="vv";
        let result = calculate_movement_count(&forward.to_string());
        assert_eq!(11, result);
    }

    #[test] //roygbv
    fn calc_test_3() {
        let forward ="bo";
        let result = calculate_movement_count(&forward.to_string());
        assert_eq!(7, result);
    }

    #[test] //roygbv
    fn max_test() {
        let forward ="rybryb";
        let result = calculate_max_moves(&forward.to_string());
        assert_eq!(32, result);
    }

}