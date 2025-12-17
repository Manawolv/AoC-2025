use std::fs;

fn part1(lights: &Vec<bool>, buttons: &Vec<Vec<usize>>, pos: usize) -> u32 {
    if pos >= buttons.len() {
        for l in lights {
            if *l {
                return u32::MAX;
            }
        }
        return 0;
    }
    let b = &buttons[pos];
    let mut new_lights: Vec<bool> = lights.iter().copied().collect();
    for l in b {
        new_lights[*l] = !new_lights[*l];
    }
    std::cmp::min(part1(&new_lights, buttons, pos + 1).saturating_add(1), part1(lights, buttons, pos + 1))
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let mut machines: Vec<(Vec<bool>, Vec<Vec<usize>>, Vec<u64>)> = Vec::new();
    for line in contents.lines() {
        let cont: Vec<&str> = line.split_whitespace().collect();
        let lights: Vec<char> = cont[0].chars().collect();
        let mut light_state = Vec::new();
        for i in 1..lights.len()-1 {
            if lights[i] == '.' {
                light_state.push(false);
            } else {
                assert!(lights[i] == '#');
                light_state.push(true);
            }
        }
        let mut buttons = Vec::new();
        for i in 1..cont.len()-1 {
            let button = cont[i].trim_matches(|c| c == '(' || c == ')')
                                .split(',')
                                .map(|n| n.parse().expect("not a number"))
                                .collect();
            buttons.push(button);
        }
        let joltage = cont.last().expect("empty?")
                                 .trim_matches(|c| c == '{' || c == '}')
                                 .split(',')
                                 .map(|n| n.parse().expect("not a number"))
                                 .collect();
        machines.push((light_state, buttons, joltage));
    }
    let mut sum = 0;
    for (l, b, _) in machines.iter() {
        sum += part1(&l, &b, 0);
    }
    println!("Part 1: {sum}");
    for (_, buttons, joltages) in machines.iter() {
        let mut states: u128 = 1;
        for b in buttons {
            let mut min = u64::MAX;
            for l in b {
                min = std::cmp::min(joltages[*l], min);
            }
            states *= (min + 1) as u128;
        }
        println!("{}", states.ilog2());
    }
}
