use std::collections::HashMap;
use std::ops::Index;

pub fn solve(input: &Vec<String>) -> i32 {
    let letters: Vec<char> = input.get(0).unwrap().chars().collect();
    let mut colours: HashMap<char, i32> = HashMap::new();

    "roygbv".chars()
        .collect::<Vec<char>>()
        .iter()
        .enumerate()
        .for_each(|(index, char)| {
            colours.insert(*char, index.try_into().unwrap());
        });

    let colours_length: i32 = colours.len().try_into().unwrap();
    let mut current_index = 0;
    let mut total_distance = 0;

    letters.iter().for_each(|letter| {
        let next_index = colours.index(&letter);

        total_distance += match *next_index == current_index {
            true => colours_length,
            false => ((next_index - current_index) + colours_length) % colours_length,
        };

        current_index = *next_index;
    });

    total_distance
}
