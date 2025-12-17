use std::fs;
use std::vec::Vec;

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let banks = contents.split_whitespace();

    let mut sum = 0;
    for bank_str in banks {
        let mut bank: Vec<u64> = Vec::new();
        for c in bank_str.chars() {
            bank.push(c.to_digit(10).unwrap().into());
        }

        let mut maxes: Vec<u64> = Vec::new();
        maxes.resize(bank.len(), 0);
        for k in 0..12 {
            let mut running_max = 0u64;
            let mut next_maxes: Vec<u64> = Vec::new();
            next_maxes.resize(bank.len(), 0);
            for i in k..bank.len() {
                let prev = if i == 0 { 0u64 } else { maxes[i - 1] };
                let candidate = prev * 10u64 + bank[i];
                if candidate > running_max {
                    running_max = candidate;
                }
                next_maxes[i] = running_max;
            }
            maxes = next_maxes;
        }
        sum = sum + maxes[maxes.len()-1];
        // let mut max_ones: Vec<u32> = Vec::new();
        // let mut running_max = 0;
        // for d in bank.iter().rev() {
        //     if *d > running_max {
        //         running_max = *d;
        //     }
        //     max_ones.push(running_max);
        // }
        // let max_ones: Vec<u32> = max_ones.iter().copied().rev().collect();
        // running_max = 0;
        // for i in 0..bank.len()-1 {
        //     let candidate = bank[i] * 10 + max_ones[i + 1];
        //     if candidate > running_max {
        //         running_max = candidate;
        //     }
        // }
        // sum = sum + running_max;
    }
    println!("Sum is {sum}");
}
