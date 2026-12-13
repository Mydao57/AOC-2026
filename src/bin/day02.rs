use std::fs;

fn part1(input: &str) -> u64 {
    let colors = "roygbv";
    let mut pos: i64 = 0;
    let mut total: i64 = 0;

    for c in input.trim().chars() {
        let idx = colors.find(c).unwrap() as i64;
        let mut dist = (idx - pos).rem_euclid(6);
        if dist == 0 {
            dist = 6;
        }
        total += dist;
        pos = idx;
    }

    total as u64
}

fn part2(input: &str) -> u64 {
    let colors = "roygbv";
    let mut counts = [0usize; 6];
    for c in input.trim().chars() {
        counts[colors.find(c).unwrap()] += 1;
    }

    let n: usize = counts.iter().sum();
    let mut pos: usize = 0; // départ sur rouge
    let mut total: u64 = 0;

    for _ in 0..n {
        for k in 0..6 {
            let idx = (pos + 6 - k) % 6; // couleur à pos - k (modulo 6)
            if counts[idx] > 0 {
                counts[idx] -= 1;
                total += (6 - k) as u64;
                pos = idx;
                break;
            }
        }
    }

    total
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").unwrap();
    println!("part1: {}", part1(&input));
    println!("part2: {}", part2(&input));
}
