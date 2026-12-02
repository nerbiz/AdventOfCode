use std::collections::HashMap;

pub fn solve(numbers: &Vec<String>) -> i32 {
    let mut occurrences: HashMap<&String, i32> = HashMap::new();

    numbers.iter().for_each(|number| {
        *occurrences.entry(number).or_insert(0) += 1;
    });

    let mut occurrence_entries: Vec<(&String, i32)> = occurrences
        .iter()
        .map(|entry| (*entry.0, *entry.1))
        .collect();

    occurrence_entries.sort_by(|a, b| a.1.cmp(&b.1));

    occurrence_entries
        .iter()
        .take(3)
        .map(|entry| entry.0.parse::<i32>().unwrap())
        .product()
}
