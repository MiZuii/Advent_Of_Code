use std::fs::File;
use std::io::Read;

use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::cmp::Ordering;

#[derive(Debug)]
struct Region {
    map: Vec<Vec<char>>,
    problems: Vec<Subproblem>,
}

#[derive(Debug)]
struct Subproblem {
    start: Pos,
    end: Pos,
}

type Pos = (usize, usize);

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

        let mut problems = Vec::<Subproblem>::new();
        for subproblem_i in 0..subproblems_cnt {
            let mut sp = Subproblem {
                start: (0, 0),
                end: (0, 0),
            };

            for rowi in 1..vectorized.len() - 1 {
                for coli in (subproblem_i * (subproblem_width + 1)) + 1
                    ..((subproblem_i + 1) * (subproblem_width + 1)) + 1
                {
                    if vectorized[rowi][coli] == '@' {
                        sp.start = (rowi, coli);
                    } else if vectorized[rowi][coli] == 'S' {
                        sp.end = (rowi, coli);
                    }
                }
            }

            problems.push(sp);
        }

        res.push(Region { 
            map: vectorized,
            problems
        });
    }

    res
}

type State = Vec<Pos>;

#[derive(Clone, Eq, PartialEq)]
struct QueueEntry {
    dist: usize,
    state: State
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

fn get_neighboring_state(dir: char, current: &State, map: &Vec<Vec<char>>) -> State {
    let mut new_state = State::new();
    for pos in current {
        let shift = char_to_shift(dir);
        let new_pos = (
            pos.0.wrapping_add_signed(shift.0),
            pos.1.wrapping_add_signed(shift.1),
        );
        if map[new_pos.0][new_pos.1] != '#' {
            new_state.push(new_pos);
        } else {
            new_state.push(*pos);
        }
    }
    new_state
}

fn char_to_shift(c: char) -> (isize, isize) {
    match c {
        'D' => (1, 0),
        'R' => (0, 1),
        'L' => (0, -1),
        'U' => (-1, 0),
        _ => panic!(),
    }
}

fn solve_region(reg: &Region) -> usize {
    let mut dist: HashMap<State, usize> = HashMap::new();
    let mut queue: BinaryHeap<QueueEntry> = BinaryHeap::new();

    let start_state = reg.problems.iter().map(|e| e.start).collect::<Vec<Pos>>();
    let end_state = reg.problems.iter().map(|e| e.end).collect::<Vec<Pos>>();

    let initial_heuristic_val = heuristic(&start_state, &end_state);
    dist.insert(start_state.clone(), 0);
    queue.push(QueueEntry{
        dist: initial_heuristic_val,
        state: start_state.clone()
    });

    loop {
        let n = queue.pop().unwrap();

        let state = &n.state;
        let d = dist[state];

        if *state == end_state {
            return d;
        }

        if n.dist > d + heuristic(state, &end_state) {
            continue;
        }

        for nc in ['D', 'R', 'L', 'U'] {

            let n = get_neighboring_state(nc, state, &reg.map);

            let nd = dist.get(&n).unwrap_or(&usize::MAX);

            let new_distance = d + 1;
            if new_distance < *nd {
                dist.insert(n.clone(), new_distance);
                queue.push(QueueEntry {
                    dist: new_distance + heuristic(&n, &end_state),
                    state: n.clone()
                });
            }
        }
    }
}

fn heuristic(state: &State, end_state: &State) -> usize {
    let mut res = 0;
    for i in 0..end_state.len() {
        res = res.max((end_state[i].0.abs_diff(state[i].0)) + (end_state[i].1.abs_diff(state[i].1)));
    }
    res
}

fn solution(input: String) -> Option<String> {
    let regions = parse(input);

    let res = regions.iter()
        .map(|region| {
            let sol = solve_region(region);
            println!("{sol}");
            sol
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
