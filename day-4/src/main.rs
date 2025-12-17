use std::fs;
use std::vec::Vec;

const DIRS: [(isize, isize); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

fn check(grid: &Vec<Vec<bool>>, i: usize, j: usize) -> bool {
    if !grid[i][j] {
        return false;
    }

    let mut adj = 0;
    for d in DIRS {
        if grid[(i as isize + d.0) as usize][(j as isize + d.1) as usize] {
            adj = adj + 1;
        }
    }

    return adj < 4;
}

fn remove(grid: &mut Vec<Vec<bool>>, i: usize, j: usize) -> u32 {
    grid[i][j] = false;
    let mut cnt = 1;
    for d in DIRS {
        let ni = (i as isize + d.0) as usize;
        let nj = (j as isize + d.1) as usize;
        if check(grid, ni, nj) {
            cnt = cnt + remove(grid, ni, nj);
        }
    }
    return cnt;
}

fn scan(grid: &mut Vec<Vec<bool>>) -> u32 {
    let mut cnt = 0;
    for i in 1..grid.len()-1 {
        for j in 1..grid[i].len()-1 {
            if check(grid, i, j) {
                cnt = cnt + remove(grid, i, j);
            }
        }
    }
    return cnt;
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let lines = contents.split_whitespace();
    let mut grid = Vec::new();
    grid.push(Vec::new());
    for l in lines {
        grid.push(Vec::new());
        let last = grid.len() - 1;
        grid[last].push(false);
        for c in l.chars() {
            grid[last].push(c == '@');
        }
        grid[last].push(false);
    }
    grid.push(Vec::new());
    for _ in 0..grid[1].len() {
        let last = grid.len() - 1;
        grid[0].push(false);
        grid[last].push(false);
    }

    let mut cnt = 0;
    loop {
        let removed = scan(&mut grid);
        if removed == 0 {
            break;
        }
        cnt = cnt + removed;
    }

    println!("Number of removable rolls: {cnt}");
    // 8746
}
