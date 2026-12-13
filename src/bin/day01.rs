use std::collections::HashMap;
use std::fs;

fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let id: u64 = line.trim().parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u64, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    sorted.iter().take(3).map(|(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let id: u64 = line.trim().parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(u64, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1));

    sorted.iter().take(3).map(|(id, _)| id).product()
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    println!("part1: {}", part1(&input));
    println!("part2: {}", part2(&input));
}
