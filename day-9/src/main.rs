use std::fs;

fn part1(points: &Vec<(i64, i64)>) {
    let mut max = 0;
    for p1 in points.iter() {
        for p2 in points.iter() {
            let length = (p1.0 - p2.0).abs() + 1;
            let height = (p1.1 - p2.1).abs() + 1;
            let area = length * height;
            max = std::cmp::max(max, area);
        }
    }
    println!("Part 1: {max}");
}

fn between(x: i64, x1: i64, x2: i64) -> bool {
    let xmin = std::cmp::min(x1, x2);
    let xmax = std::cmp::max(x1, x2);
    return x > xmin && x < xmax;
}

fn part2(points: &Vec<(i64, i64)>) {
    let n = points.len();
    let mut max = 0;
    // O(n^3), with some assumption that no "excluded" region of the rectangle
    // is "filled in" by the snake
    // can get rid of the assumption for sure, but annoying, not sure if better
    // than O(n^3) possible, maybe O(n^2log(n))
    for (x1, y1) in points.iter() {
        'cand: for (x2, y2) in points.iter() {
            for i in 0..n {
                let (xb, yb) = points[i];

                if between(xb, *x1, *x2) && between(yb, *y1, *y2) {
                    continue 'cand;
                }

                let (xe, ye) = points[(i + 1) % n];
                if xb == xe {
                    if between(xb, *x1, *x2) {
                        if between(*y1, yb, ye) {
                            continue 'cand;
                        }
                        if between(*y2, yb, ye) {
                            continue 'cand;
                        }
                        if *y1 == yb && *y2 == ye {
                            continue 'cand;
                        }
                        if *y2 == yb && *y1 == ye {
                            continue 'cand;
                        }
                    }
                } else {
                    assert!(yb == ye);
                    if between(yb, *y1, *y2) {
                        if between(*x1, xb, xe) {
                            continue 'cand;
                        }
                        if between(*x2, xb, xe) {
                            continue 'cand;
                        }
                        if *x1 == xb && *x2 == xe {
                            continue 'cand;
                        }
                        if *x2 == xb && *x1 == xe {
                            continue 'cand;
                        }
                    }
                }
            }
            let length = (x1 - x2).abs() + 1;
            let height = (y1 - y2).abs() + 1;
            let area = length * height;
            // println!("{x1}, {y1}; {x2}, {y2}");
            // println!("{area}");
            max = std::cmp::max(max, area);
        }
    }
    println!("Part 2: {max}");
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");
    let points: Vec<(i64, i64)> = contents.lines()
                                          .map(|l| l.split(",")
                                                    .map(|n| n.trim()
                                                              .parse()
                                                              .expect("not a number"))
                                                    .collect())
                                          .map(|v: Vec<i64>| (v[0], v[1]))
                                          .collect();
    part1(&points);
    part2(&points);
}
