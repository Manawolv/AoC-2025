use std::fs;

fn rotate(piece: &[[bool; 3]; 3], r: u8) -> [[bool; 3]; 3] {
    let mut ret = [[false; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let (ti, tj) = match r {
                0 => (i, j),
                1 => (j, 2-i),
                2 => (2-i, 2-j),
                3 => (2-j, i),
                _ => panic!("unexpected"),
            };
            ret[ti][tj] = piece[i][j];
        }
    }
    ret
}

fn check(board: &Vec<Vec<bool>>, shape: &[[bool; 3]; 3], x: usize, y: usize) -> bool {
    for i in 0..3 {
        for j in 0..3 {
            if board[x+i][y+j] && shape[i][j] {
                return false;
            }
        }
    }
    true
}

fn part1(board: &mut Vec<Vec<bool>>, shapes: &Vec<Vec<[[bool; 3]; 3]>>, shape_sizes: &Vec<u32>, num_packets: &mut Vec<u32>, startx: usize, free_left: u32) -> bool {
    let mut i = 0;
    loop {
        if num_packets[i] != 0 {
            break;
        }
        i += 1;
        if i >= num_packets.len() {
            return true;
        }
    }

    let mut new_free_left = free_left;

    if free_left == 0 {
        let mut free = 0;
        for x in 0..board.len() {
            'cand: for y in 0..board[x].len() {
                for rx in (std::cmp::max(0, x as isize -2) as usize)..std::cmp::min(board.len()-2,x+1) {
                    for ry in (std::cmp::max(0, y as isize -2) as usize)..std::cmp::min(board[rx].len()-2,y+1) {
                        for j in i..shapes.len() {
                            for curr in shapes[j].iter() {
                                if curr[x-rx][y-ry] && check(board, curr, rx, ry) {
                                    free += 1;
                                    continue 'cand;
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut remaining = 0;
        for j in i..shapes.len() {
            remaining += shape_sizes[j] * num_packets[j];
        }
        if free < remaining {
            return false;
        }
        new_free_left = free - remaining;
    }

    new_free_left = if 9-shape_sizes[i] > new_free_left { 0 } else {new_free_left - (9 - shape_sizes[i])};

    num_packets[i] -= 1;
    // none of the shapes have one full column or row free
    for x in startx..board.len()-2 {
        for y in 0..board[x].len()-2 {
            for curr in shapes[i].iter() {
                if !check(board, curr, x, y) {
                    continue;
                }
                for i in 0..3 {
                    for j in 0..3 {
                        if curr[i][j] {
                            board[x+i][y+j] = true;
                        }
                    }
                }
                let new_startx = if num_packets[i] > 0 { x } else { 0 };
                if part1(board, shapes, shape_sizes, num_packets, new_startx, new_free_left) {
                    return true;
                }
                for i in 0..3 {
                    for j in 0..3 {
                        if curr[i][j] {
                            board[x+i][y+j] = false;
                        }
                    }
                }
            }
        }
    }
    num_packets[i] += 1;
    return false;
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let mut pieces = Vec::new();
    let mut lines = contents.lines();
    for _ in 0..6 {
        lines.next();
        let mut piece = [[false; 3]; 3];
        for i in 0..3 {
            let cs = lines.next().expect("unexpected end").trim().chars().map(|c| match c {
                '#' => true,
                '.' => false,
                _ => panic!("unexpected char"),
            });
            for (j, c) in cs.enumerate() {
                piece[i][j] = c;
            }
        }
        lines.next();
        pieces.push(piece);
    }

    let mut cnt = 0;
    loop {
        let l = match lines.next() {
            Some(l) => l,
            None => break,
        };
        let (shape, packets) = l.split_once(":").unwrap();
        let (width, height) = shape.split_once("x").unwrap();
        let mut packets = packets.trim().split_whitespace().map(|n| n.parse().unwrap()).collect();
        let mut board = vec![vec![false; width.parse().unwrap()]; height.parse().unwrap()];
        let piece_sizes = pieces.iter().map(|p| {
            let mut size = 0;
            for row in p {
                for c in row {
                    if *c {
                        size += 1;
                    }
                }
            }
            size
        }).collect();
        let pieces = pieces.iter().map(|p| {
            let mut rotations: Vec<[[bool; 3]; 3]> = Vec::new();
            'rots: for r in 0..4 {
                let rotation = rotate(&p, r);
                'others: for other in rotations.iter() {
                    for i in 0..3 {
                        for j in 0..3 {
                            if other[i][j] != rotation[i][j] {
                                continue 'others;
                            }
                        }
                    }
                    continue 'rots;
                }
                rotations.push(rotation);
            }
            rotations
        }).collect();
        if part1(&mut board, &pieces, &piece_sizes, &mut packets, 0, 0) {
            cnt += 1;
        }
        println!("{l} done!");
    }
    println!("Part 1: {cnt}");
}
