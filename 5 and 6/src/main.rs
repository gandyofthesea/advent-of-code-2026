use std::collections::HashMap;
use std::fs::File;
use std::io::{Error, Read};
use std::ops::Index;
use std::ptr::hash;

fn main() -> Result<(), Error>{
    let strings = get_file_content_as_array_strings()?;
    let result = calculate_squares_in_file(strings)?;
    println!("No. of squares: {}", result);
    return Ok(())
}

fn calculate_squares_in_file(arr: Vec<String>) -> Result<i32, Error> {
    let mut hash_map = HashMap::<usize, char>::new();
    for s in arr {
       let index_col: Vec<_> = s.char_indices().filter(|(_, c)| *c == '#').map(|(i, _)| i).collect();
        for b in index_col {
            hash_map.insert(b, '#');
        }
    }
    for i in 0..hash_map.len() {
        hash_map[i]
    }
    return Ok(1)
}

fn get_file_content_as_array_strings() -> Result<Vec<String>, Error> {
    let mut file = File::open("data.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut result = Vec::<String>::new();
    for s in contents.lines() {
        result.push(s.to_string())
    }
    Ok(result)
}
