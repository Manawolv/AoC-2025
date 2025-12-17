use std::fs;
use std::vec::Vec;

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let lines = contents.split_whitespace();
    let mut ranges = Vec::new();
    let mut queries: Vec<u64> = Vec::new();
    for l in lines {
        if l.contains("-") {
            ranges.push(l);
        } else {
            queries.push(l.trim().parse().expect("Query not a number"));
        }
    }

    let mut all_ranges_vector = Vec::new();
    for r in ranges {
        let endpoints: Vec<&str> = r
            .split("-")
            .collect();
        let first: u64 = endpoints[0]
            .trim().parse().expect("Endpoint not a number");
        let second: u64 = endpoints[1]
            .trim().parse().expect("Endpoint not a number");

        all_ranges_vector.push((first, 1));
        all_ranges_vector.push((second + 1, -1));
    }
    all_ranges_vector.sort();

    let mut state = 0;
    let mut ranges = Vec::new();
    for e in all_ranges_vector {
        if state == 0 {
            assert!(e.1 == 1);
            state += e.1;
            ranges.push(e);
            continue;
        }
        state += e.1;
        if state == 0 {
            assert!(e.1 == -1);
            ranges.push(e);
        }
    }

    let mut cnt = 0;
    for q in queries {
        match ranges.binary_search(&(q, 0)) {
            Ok(_) => panic!("This element should not be contained"),
            Err(idx) => {
                if idx >= ranges.len() {
                    continue;
                }
                if ranges[idx].1 == -1 {
                    cnt += 1;
                } else if ranges[idx].0 == q {
                    cnt += 1;
                }
            }
        }
    }

    println!("Fresh count: {cnt}");

    let mut cnt: i64 = 0;
    for e in ranges {
        cnt -= e.1 * e.0 as i64;
    }

    println!("Total fresh count: {cnt}");
}
