use std::fs;
use std::vec::Vec;

fn union(union_find: &mut Vec<usize>, set_sizes: &mut Vec<usize>, i: usize, j: usize) -> bool {
    let r1 = find(union_find, i);
    let r2 = find(union_find, j);
    if r1 == r2 {
        return false;
    }
    union_find[r2] = r1;
    set_sizes[r1] += set_sizes[r2];
    return true;
}

fn find(union_find: &mut Vec<usize>, i: usize) -> usize {
    let mut c = i;
    while union_find[c] != c {
        let next = union_find[c];
        union_find[c] = union_find[next];
        c = next;
    }
    c
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");
    const NUM_CONNECTIONS: usize = 1000;
    let points: Vec<Vec<i64>> = contents.lines()
        .map(|l| l.split(",")
                  .map(|c| c.trim().parse().expect("not a number"))
                  .collect())
        .collect();
    let mut edges = Vec::new();
    let mut union_find = Vec::new();
    let mut set_sizes = Vec::new();
    for (i, p1) in points.iter().enumerate() {
        union_find.push(i);
        set_sizes.push(1);
        for (j, p2) in points.iter().enumerate() {
            if i >= j {
                continue;
            }
            let dist: i64 = p1.iter()
                .zip(p2.iter())
                .map(|(c1, c2)| c1 - c2)
                .map(|d| d * d)
                .sum();
            edges.push((dist, i, j));
        }
    }
    edges.sort();

    // part 1 (lol who needs functions)
    // for k in 0..NUM_CONNECTIONS {
    //     let (_, i, j) = edges[k];
    //     union(&mut union_find, &mut set_sizes, i, j);
    //     // println!("Connect {i} and {j}");
    //     // print!("Sizes: ");
    //     // for s in set_sizes.iter() {
    //     //     print!("{s}, ");
    //     // }
    //     // println!("");
    // }
    // let mut sizes: Vec<usize> = set_sizes.into_iter()
    //     .enumerate()
    //     .filter(|(i, _)| union_find[*i] == *i)
    //     .map(|(_, s)| s)
    //     .collect();
    // sizes.sort_by(|a, b| b.cmp(a));
    // let res = sizes[0] * sizes[1] * sizes[2];
    // println!("Res: {res}");

    // part 2
    let mut cnt = 0;
    let mut k = 0;
    while cnt < points.len() - 1 {
        let (_, i, j) = edges[k];
        if (union(&mut union_find, &mut set_sizes, i , j)) {
            cnt += 1;
        }
        k += 1;
    }
    let (_, i, j) = edges[k - 1];
    let res = points[i][0] * points[j][0];
    println!("Res: {res}");
}
