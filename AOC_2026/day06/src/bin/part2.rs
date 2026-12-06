use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::str::Lines;

use nalgebra::Matrix3;
use nalgebra::Vector3;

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

fn get_next_edge_or_corner(id: &u32, g: &Graph, v: &HashSet<u32>) -> Option<u32> {
    if g[id].len() == 2 {
        return None;
    }

    for nid in &g[id] {
        if (g[nid].len() == 2 || g[nid].len() == 3) && !v.contains(nid) {
            return Some(*nid);
        }
    }
    None
}

fn pos_max(pos: &mut (u32, u32), other: &(u32, u32)) {
    pos.0 = std::cmp::max(pos.0, other.0);
    pos.1 = std::cmp::max(pos.1, other.1);
}

fn solution(input: String) -> Option<String> {
    let graph = load(input.lines());
    let mut net: HashMap<u32, (u32, u32)> = HashMap::new();
    let mut state: Vec<u32> = Vec::new();
    let mut visited = HashSet::<u32>::new();

    let start = get_random_corner_id(&graph);
    net.insert(start, (0, 0));
    visited.insert(start);

    // fill edges
    let mut it = graph[&start].iter();
    let mut pid = start;
    let mut id = it.next().copied().unwrap();
    let tmp_id = id;
    // increasing x
    loop {
        net.insert(id, (net.get(&pid).unwrap().0 + 1, 0));
        visited.insert(id);
        pid = id;
        let nid_option = get_next_edge_or_corner(&pid, &graph, &visited);
        match nid_option {
            Some(nid) => id = nid,
            None => break,
        }
    }

    // increasing y
    id = it.next().copied().unwrap();
    pid = start;
    loop {
        net.insert(id, (0, net.get(&pid).unwrap().1 + 1));
        visited.insert(id);
        pid = id;
        let nid_option = get_next_edge_or_corner(&pid, &graph, &visited);
        match nid_option {
            Some(nid) => id = nid,
            None => break,
        }
    }

    // fill middle
    let mut not_filled_start: Option<u32> = None;
    for nid in &graph[&tmp_id] {
        if !visited.contains(nid) {
            not_filled_start = Some(*nid);
        }
    }
    state.push(not_filled_start.unwrap());

    loop {
        let mut next_state: HashSet<u32> = HashSet::new();
        for id in &state {
            visited.insert(*id);
            let mut pos: (u32, u32) = (0, 0);
            for nid in &graph[id] {
                if visited.contains(nid) {
                    pos_max(&mut pos, &net[nid]);
                } else {
                    next_state.insert(*nid);
                }
            }
            net.insert(*id, pos);
        }

        if next_state.is_empty() {
            break;
        }

        state = next_state.into_iter().collect();
    }

    let nq1 = net.get(&1).unwrap();
    let nq2 = net.get(&2).unwrap();
    let nq3 = net.get(&3).unwrap();
    
    // let p: Matrix3<f64> = Matrix3::new(11.0, 10.0, 12.0, 20.0, 22.0, 20.0, 1.0, 1.0, 1.0);
    let p: Matrix3<f64> = Matrix3::new(47.0, 29.0, 56.0, 30.0, 59.0, 35.0, 1.0, 1.0, 1.0);
    let q: Matrix3<f64> = Matrix3::new(
        nq1.0 as f64,
        nq2.0 as f64,
        nq3.0 as f64,
        nq1.1 as f64,
        nq2.1 as f64,
        nq3.1 as f64,
        1.0,
        1.0,
        1.0,
    );
    
    let q_inv = q.try_inverse().unwrap();
    let m = p * q_inv;
    
    // let np = net.get(&7).unwrap();
    let np = net.get(&2026).unwrap();
    let pt: Vector3<f64> = Vector3::new(np.0 as f64, np.1 as f64, 1.0);

    let res = m * pt;

    Some(format!("{res}"))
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
