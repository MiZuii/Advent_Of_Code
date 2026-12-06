use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::str::Lines;

type Graph = HashMap<u32, HashSet<u32>>;

fn load(lines: Lines) -> Graph {
    let mut g = HashMap::<u32, HashSet<u32>>::new();

    for line in lines {
        let (id, neighbors) = line.split_once('-').unwrap();
        let uid: u32 = id.parse().unwrap();
        for neighbor in neighbors.split(',') {
            let nid: u32 = neighbor.parse().unwrap();

            g.entry(uid).or_insert(HashSet::<u32>::new()).insert(nid);
            g.entry(nid).or_insert(HashSet::<u32>::new()).insert(uid);
        }
    }

    g
}

fn get_random_corner_id(g: &Graph) -> u32 {
    for entry in g {
        if entry.1.len() == 2 {
            return *entry.0;
        }
    }

    panic!("Graph has no corners !!!!");
}

fn solution(input: String) -> Option<u32> {
    let graph = load(input.lines());

    let mut visited = HashSet::<u32>::new();
    let mut id = get_random_corner_id(&graph);
    let mut path: Vec<u32> = Vec::new();

    loop {
        visited.insert(id);
        path.push(id);

        let preres = graph[&id]
            .iter()
            .filter(|nid| visited.insert(**nid))
            .map(|nid| graph.get(nid).unwrap())
            .cloned()
            .reduce(|mut acc, nset| {
                acc.retain(|id| nset.contains(id));
                acc
            });

        if let Some(upreres) = preres {
            let res: Vec<u32> = upreres
                .iter()
                .filter(|id| !visited.contains(id))
                .copied()
                .collect();

            if res.is_empty() {
                break;
            }

            if res.len() == 1 {
                id = *res.last().unwrap();
                continue;
            }

            panic!("should not happen {:?}", res);
        } else {
            break;
        }
    }

    Some(*path.get((path.len() - 1) / 2).unwrap())
}

fn main() {
    let mut f: File = File::open("input.txt").expect("Failed to open input file");
    let mut si: String = String::new();
    let _ = f.read_to_string(&mut si).expect("Failed to read input");

    let res = solution(si.into());
    match res {
        Some(answer) => {
            println!("{answer}");
        }
        None => {
            println!("answer not returned!");
        }
    }
}
