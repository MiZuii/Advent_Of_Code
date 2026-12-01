use std::fs::File;
use std::io::Read;
use std::collections::HashMap;

fn main() {
    let mut f: File = File::open("input.txt").expect("Failed to open input file");
    let mut si: String = String::new();
    let _ = f.read_to_string(&mut si).expect("Failed to read input");

    // parse input into numbers
    let mut ids: Vec<u64> = Vec::new();
    for line in si.lines() {
        ids.push(line.parse().expect("Failed to parse input"));
    }

    // count numbers
    let mut ids_count: HashMap<u64, u64> = HashMap::new();
    for id in ids {
        let id_map_entry = ids_count.get(&id);
        match id_map_entry {
            Some(mid) => { ids_count.insert(id, mid+1); }
            None => { ids_count.insert(id, 1); }
        }
    }

    // collect counts
    let mut counts: Vec<(&u64, &u64)> = ids_count.iter().collect();
    let n = std::cmp::min(counts.len(), 3);

    let res: u64;
    if n == 0 {
        res = 1;
    } else {
        let split_point = counts.len() - n;
        counts.select_nth_unstable_by_key(split_point, |entry| *entry.1);
        res = counts[split_point..].iter().map(|entry| *entry.0).product();
    }

    println!("{res}");
}
