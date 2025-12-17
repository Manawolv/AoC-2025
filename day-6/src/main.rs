use std::fs;
use std::vec::Vec;
use std::collections::HashSet;

fn part1(contents: &str) {
    let mut groups: Vec<Vec<u64>> = Vec::new();
    let mut grand_total: u64 = 0;
    for line in contents.lines() {
        let elements = line.split_whitespace();
        for (i, e) in elements.enumerate() {
            match e.parse() {
                Ok(num) => {
                    if i >= groups.len() {
                        groups.push(Vec::new())
                    }
                    groups[i].push(num);
                },
                Err(_) => {
                    if e == "+" {
                        grand_total += groups[i].iter().sum::<u64>();
                    } else {
                        assert!(e == "*");
                        let mut prod = 1;
                        for f in groups[i].iter() {
                            prod *= f;
                        }
                        grand_total += prod;
                    }
                }
            }
        }
    }
    println!("Grand Total: {grand_total}");
}

fn part2(contents: &str) {
    let mut occupied = HashSet::new();
    let mut height: usize = 0;
    let mut width = 0;
    for line in contents.lines() {
        height += 1;
        for (i, c) in line.chars().enumerate() {
            width += 1;
            if c != ' ' {
                occupied.insert(i);
            }
        }
    }
    let width = width / height;

    let lines: Vec<Vec<char>> = contents.lines().map(|l| l.chars().collect()).collect();

    let mut grand_total: u64 = 0;
    let mut op = ' ';
    let mut nums: Vec<u64> = Vec::new();
    for i in 0..width+1 {
        if !occupied.contains(&i) {
            if op == '+' {
                grand_total += nums.iter().sum::<u64>();
            } else if op == '*' {
                let mut prod: u64 = 1;
                for n in nums.iter() {
                    prod *= n;
                }
                grand_total += prod;
            } else {
                assert!(op == ' ');
            }
            op = ' ';
            nums.clear();
            continue;
        }

        if lines[height - 1][i] == '+' {
            op = '+';
        } else if lines[height - 1][i] == '*' {
            op = '*';
        } else {
            assert!(lines[height - 1][i] == ' ');
        }

        let mut num = Vec::new();
        for j in 0..height-1 {
            num.push(lines[j][i]);
        }
        let num: String = num.into_iter().collect();
        nums.push(num.trim().parse().expect("Failed parsing number"));
    }
    println!("Part 2: {grand_total}");
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    part1(&contents);
    part2(&contents);
}
