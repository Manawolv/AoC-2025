use std::fs;
use std::cmp::Ordering;
use std::cmp;
use std::collections::HashSet;

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");

    let ranges = contents.split(",");

    let mut sum = 0;

    for range in ranges {
        let endpoints: Vec<&str> = range
            .split("-")
            .collect();

        let startstr = endpoints[0].trim();
        let endstr = endpoints[1].trim();

        let start: u64 = startstr.parse()
            .expect("Huh? Not a number");
        let end: u64 = endstr.parse()
            .expect("Huh? Not a number");

        for digits in startstr.len()..=endstr.len() {
            let digits: u32 = digits.try_into().unwrap();

            let mut added = HashSet::new();

            for div in 2..=digits {
                if digits % div != 0 {
                    continue;
                }

                const TEN: u64 = 10;

                let power = TEN.pow(digits / div);

                let lower = cmp::max(start, TEN.pow(digits - 1));

                let part = lower / power.pow(div - 1);
                let mut dist = 0;

                // println!("Div {div}");
                for i in 0..div {
                    dist = dist + power.pow(i);
                }
                let dist = dist;
                // println!("Dist {dist}");
                let mut candidate = dist * part;

                loop {
                    if candidate >=lower {
                        break;
                    }
                    candidate = candidate + dist;
                }
                
                let upper = cmp::min(end, TEN.pow(digits) - 1);

                loop {
                    // println!("Candidate {candidate}");
                    match candidate.cmp(&upper) {
                        Ordering::Greater => break,
                        _ => {
                            if !added.contains(&candidate) {
                                sum = sum + candidate;
                                added.insert(candidate);
                            }
                        },
                    }
                    candidate = candidate + dist;
                }
            }
        }
    }

    println!("Sum: {sum}");
}
