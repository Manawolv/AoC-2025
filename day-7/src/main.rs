use std::fs;

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");
    let mut lines: Vec<Vec<char>> = contents.lines().map(|l| l.trim().chars().collect()).collect();
    let mut mults: Vec<Vec<u64>> = lines.iter().map(|l| l.iter().map(|_| 0).collect()).collect();

    let mut splits: u64 = 0;
    let mut timelines: u64 = 0;
    for i in 0..lines.len() {
        for j in 0..lines[i].len() {
            print!("{}", lines[i][j]);
            if lines[i][j] == 'S' || lines[i][j] == '|' {
                if lines[i][j] == 'S' {
                    mults[i][j] = 1;
                }
                if i == lines.len() - 1 {
                    timelines += mults[i][j];
                    continue;
                }
                if lines[i + 1][j] == '.' || lines[i + 1][j] == '|' {
                    lines[i + 1][j] = '|';
                    mults[i + 1][j] += mults[i][j];
                    continue;
                }
                if lines[i + 1][j] == '^' {
                    splits += 1;
                    if j > 0 {
                        lines[i + 1][j - 1] = '|';
                        mults[i + 1][j - 1] += mults[i][j];
                    }
                    if j < lines[i + 1].len() - 1 {
                        lines[i + 1][j + 1] = '|';
                        mults[i + 1][j + 1] += mults[i][j];
                    }
                    continue;
                }
                assert!(false);
            }
        }
        println!("");
    }
    println!("Splits: {splits}");
    println!("Timelines: {timelines}");
}
