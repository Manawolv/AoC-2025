use std::fs;

fn part1(reverse_graph: &Vec<Vec<usize>>, res: &mut Vec<Option<u64>>, start: usize, end: usize) -> u64 {
    if start == end {
        res[end] = Some(1);
        return 1;
    }
    match res[end] {
        Some(x) => return x,
        _ => (),
    }

    let mut sum = 0;
    for p in reverse_graph[end].iter() {
        sum += part1(reverse_graph, res, start, *p);
    }
    res[end] = Some(sum);
    return sum;
}

fn main() {
    let contents = fs::read_to_string("input")
        .expect("Failed to read file");
    let mut machines = Vec::new();
    for l in contents.lines() {
        let (m, _) = l.split_once(":").unwrap();
        machines.push(m);
    }
    machines.push("out");
    machines.sort();
    let mut graph = vec![Vec::new(); machines.len()];
    for l in contents.lines() {
        let (m, list) = l.split_once(":").unwrap();
        let list = list.split_whitespace();
        let index = machines.binary_search(&m).expect("Machine not in list");
        for n in list {
            let n_index = machines.binary_search(&n).expect("Next not in list");
            graph[index].push(n_index);
        }
    }

    let start = machines.binary_search(&"you").expect("You not in list");
    let end = machines.binary_search(&"out").expect("Out not in list");

    let mut reverse_graph = vec![Vec::new(); machines.len()];
    for (i, v) in graph.iter().enumerate() {
        for n in v {
            reverse_graph[*n].push(i);
        }
    }
    
    let mut res = vec![None; machines.len()];
    let r = part1(&reverse_graph, &mut res, start, end);
    println!("Part 1: {r}");

    // part 2
    let start = machines.binary_search(&"svr").expect("svr not in list");
    let fft = machines.binary_search(&"fft").expect("fft not in list");
    let dac = machines.binary_search(&"dac").expect("dac not in list");
    let mut res = vec![None; machines.len()];
    let start_fft = part1(&reverse_graph, &mut res, start, fft);
    let mut res = vec![None; machines.len()];
    let start_dac = part1(&reverse_graph, &mut res, start, dac);
    let mut res = vec![None; machines.len()];
    let fft_dac = part1(&reverse_graph, &mut res, fft, dac);
    let mut res = vec![None; machines.len()];
    let dac_fft = part1(&reverse_graph, &mut res, dac, fft);
    let mut res = vec![None; machines.len()];
    let dac_end = part1(&reverse_graph, &mut res, dac, end);
    let mut res = vec![None; machines.len()];
    let fft_end = part1(&reverse_graph, &mut res, fft, end);

    let r = start_fft * fft_dac * dac_end + start_dac * dac_fft * fft_end;
    println!("Part 2: {r}");
}
