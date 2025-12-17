use std::fs;

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");
    
    let insts = contents.split_whitespace();

    let mut pos = 50;
    let mut count1 = 0;
    let mut count2 = 0;

    for val in insts {
        let num = &val[1..];
        let num: i32 = num.trim().parse().expect("Expected number");
        if val.chars().nth(0).unwrap() == 'R' {
            pos = pos + num;
            count2 = count2 + pos / 100;
            pos = pos % 100;
        } else {
            if pos == 0 {
                pos = pos + 100;
            }
            pos = pos - num;
            count2 = count2 + (100 - pos) / 100;
            pos = pos % 100;
            if pos < 0 {
                pos = pos + 100;
            }
        }
        if pos == 0 {
            count1 = count1 + 1;
        }
    }
    println!("Password Part 1: {count1}");
    println!("Password Part 2: {count2}"); 
}
