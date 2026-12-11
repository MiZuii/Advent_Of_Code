use std::fs::File;
use std::io::Read;

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::BinaryHeap;
use std::cmp::Ordering;

type Region = Vec<Subproblem>;

#[derive(Debug)]
struct Subproblem {
    map: HashMap<ID, HashSet<ID>>,
    start: ID,
    end: ID,
}

type ID = (usize, usize);

fn get_neighbors(rowi: usize, coli: usize, map: &Vec<Vec<char>>) -> HashSet<ID> {
    let mut res = HashSet::new();

    if map[rowi + 1][coli] != '#' {
        res.insert((rowi + 1, coli));
    }
    if map[rowi][coli + 1] != '#' {
        res.insert((rowi, coli + 1));
    }
    if map[rowi - 1][coli] != '#' {
        res.insert((rowi - 1, coli));
    }
    if map[rowi][coli - 1] != '#' {
        res.insert((rowi, coli - 1));
    }

    res
}

fn parse(input: String) -> Vec<Region> {
    let mut res = Vec::<Region>::new();

    let splits = input.split("\n\n");

    for region in splits {
        let vectorized: Vec<Vec<char>> = region
            .lines()
            .map(|e| e.chars().collect())
            .collect::<Vec<Vec<char>>>();

        let subproblems_cnt = vectorized.iter().flatten().filter(|e| **e == '@').count();
        let subproblem_width = ((vectorized[0].len() - 1) / subproblems_cnt) - 1;

        let mut region: Region = Region::new();
        for subproblem_i in 0..subproblems_cnt {
            let mut sp = Subproblem {
                map: HashMap::new(),
                start: (0, 0),
                end: (0, 0),
            };

            for rowi in 1..vectorized.len() - 1 {
                for coli in (subproblem_i * (subproblem_width + 1)) + 1
                    ..((subproblem_i + 1) * (subproblem_width + 1)) + 1
                {
                    if vectorized[rowi][coli] != '#' {
                        sp.map
                            .insert((rowi, coli), get_neighbors(rowi, coli, &vectorized));

                        if vectorized[rowi][coli] == '@' {
                            sp.start = (rowi, coli);
                        } else if vectorized[rowi][coli] == 'S' {
                            sp.end = (rowi, coli);
                        }
                    }
                }
            }

            region.push(sp);
        }

        res.push(region);
    }

    res
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct QueueEntry {
    dist: usize,
    pos: ID
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.dist.cmp(&self.dist)
    }
}

fn solve_problem(problem: &Subproblem) -> usize {
    let mut dist: HashMap<ID, usize> = HashMap::new();
    let mut queue: BinaryHeap<QueueEntry> = BinaryHeap::new();

    dist.insert(problem.start, 0);
    queue.push(QueueEntry{dist: 0, pos: problem.start});

    loop {
        let n = queue.pop().unwrap();

        let id = n.pos;
        let d = dist[&id];

        if id == problem.end {
            return d;
        }

        if n.dist > d {
            continue;
        }

        for n in &problem.map[&id] {
            let nd = dist.get(n).unwrap_or(&usize::MAX);

            if d + 1 < *nd {
                dist.insert(*n, d+1);
                queue.push(QueueEntry { dist: d+1, pos: *n });
            }
        }
    }
}

fn solution(input: String) -> Option<String> {
    let regions = parse(input);

    let res = regions.iter()
        .map(|region| {
            region.iter()
                .map(|p| {
                    solve_problem(p)
                })
                .sum::<usize>()
        })
        .reduce(|mut acc, e| {acc *= e; acc} )
        .unwrap();
    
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
