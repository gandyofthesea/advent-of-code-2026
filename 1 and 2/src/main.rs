use std::collections::HashMap;
use std::fs::File;
use std::io::{stdin, Error, Read};

fn main() -> Result<(), Error>{
    let upper = get_sort_direction();
    let  numbers = grab_data()?;

    let res: Vec<i32> = if upper? {
        by_frequency(&numbers, &upper_set)
    } else {
        by_frequency(&numbers, &lower_set)
    };

    println!("{}", res[0] * res[1] * res[2]);
    Ok(())
}
fn upper_set(hash_map: HashMap<i32, usize>) -> Vec<(i32, usize)>{
    let mut sorted_result_set:Vec<(i32, usize)> = hash_map.into_iter().collect();
    sorted_result_set.sort_by(|result_tuple, second_result_tuple| second_result_tuple.1.cmp(&result_tuple.1));
    sorted_result_set
}
fn lower_set(hash_map: HashMap<i32, usize>) -> Vec<(i32, usize)>{
    let mut sorted_result_set:Vec<(i32, usize)> = hash_map.into_iter().collect();
    sorted_result_set.sort_by(|result_tuple, second_result_tuple| result_tuple.1.cmp(&second_result_tuple.1));
    sorted_result_set
}
fn get_sort_direction() -> Result<bool, Error> {
    println!("Do you want the uppermost 3 (0) or lowermost 3 (1)?");

    let mut buffer = String::new();
    stdin().read_line(&mut buffer)?;
    let res = match buffer.trim_end() {
        "0" => true,
        "1" => false,
        _ => true
    };
    Ok(res)
}

fn grab_data() -> Result<Vec<i32>, Error> {

    let mut file = File::open("data.txt")?;
    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let mut numbers = Vec::<i32>::new();
    for line in contents.lines() {
        numbers.push(line.trim().parse::<i32>().unwrap());
    }
    Ok(numbers)
}

fn by_frequency(data: &[i32], func: &dyn Fn(HashMap<i32, usize>) -> Vec<(i32, usize)>) -> Vec<i32>{

    let hash_map = data.into_iter()
        .fold(HashMap::<i32, usize>::new(), |mut m, x| {
            *m.entry(*x).or_default() += 1;
            m
        });

    if hash_map.len() < 3 {
        panic!("dataset contains too few results");
    }

    let sorted_result_set:Vec<(i32, usize)> = func(hash_map);
    sorted_result_set[0..3].iter().map(|result_tuple| result_tuple.0).collect()
}