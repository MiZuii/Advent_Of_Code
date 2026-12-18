use std::fs::File;
use std::io::Read;
use std::collections::BinaryHeap;
use std::cmp::Ordering;

#[derive(Debug)]
struct RawRoom {
    id: char,
    recursive_map: Vec<Vec<char>>,
    mundane_map: Vec<Vec<char>>,
}

enum Side {
    Left = 0,
    Top = 1,
    Right = 2,
    Bottom = 3,
}

type ResolvedRoom = [[usize; 4]; 4];

#[derive(Clone)]
struct Room {
    id: char,
    recursive_map: Vec<Vec<char>>,

    // calculated maps is a resolution of recursion steps:
    // on index i there is an every path solution for this room on depth i
    // each map is a list of relative start row index mapped to
    // path length, side and idex identifying all minimal paths
    // the values in map are ancoded as map coordinates not specifying concrete side (it can be derived from their position)
    calculated_maps: Vec<ResolvedRoom>,
}

fn parse(input: String) -> Vec<RawRoom> {
    let mut res = Vec::<RawRoom>::new();

    for string_room in input.split("\n\n\n") {
        let (raw_id, rest) = string_room.split_once("\n\n").unwrap();
        let (recursive_str, mundane_str) = rest.split_once("\n\n").unwrap();

        res.push(RawRoom {
            id: raw_id.chars().nth(6).unwrap(),
            recursive_map: recursive_str
                .trim()
                .to_owned()
                .split("\n")
                .map(|e| e.chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>(),
            mundane_map: mundane_str
                .trim()
                .to_owned()
                .split("\n")
                .map(|e| e.chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>(),
        });
    }

    res
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct QueueEntry {
    dist: usize,
    pos: (usize, usize)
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

fn run_mundane_djikstra(map: &Vec<Vec<char>>, dist: &mut Vec<Vec<usize>>, queue: &mut BinaryHeap<QueueEntry>) {
    let tmp = vec![];
    let tmp2 = vec![];
    while !queue.is_empty() {
        let u = queue.pop().unwrap();

        let upos = u.pos;
        let d = dist[upos.0][upos.1];

        if u.dist > d {
            continue;
        }

        for n in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let npos = (upos.0.wrapping_add_signed(n.0), upos.1.wrapping_add_signed(n.1));
            let current_char = map
                .get(npos.0)
                .unwrap_or(&tmp)
                .get(npos.1);
            if let Some(cchar) = current_char {
                if *cchar != '.' {
                    continue;
                }
            } else {
                continue;
            }

            let nd = dist
                .get(npos.0)
                .unwrap_or(&tmp2)
                .get(npos.1)
                .unwrap_or(&usize::MAX);

            if d + 1 < *nd {
                dist[npos.0][npos.1] = d+1;
                queue.push(QueueEntry { dist: d+1, pos: npos });
            }
        }
    }
}

fn resolve_mundane(map: &Vec<Vec<char>>) -> ResolvedRoom {
    let height = map.len();
    let width = map[0].len();

    let mut res = [[usize::MAX; 4]; 4];
    let mut dist = vec![vec![usize::MAX; width]; height];
    let mut queue: BinaryHeap<QueueEntry> = BinaryHeap::new();

    dist[(height - 1) / 2][0] = 0;
    queue.push(QueueEntry{dist: 0, pos: ((height - 1) / 2, 0)});
    run_mundane_djikstra(map, &mut dist, &mut queue);

    let left_top = dist[0][(width - 1) / 2];
    let left_right = dist[(height - 1) / 2][width - 1];
    let left_bottom = dist[height - 1][(width - 1) / 2];

    dist = vec![vec![usize::MAX; width]; height];
    dist[0][(width - 1) / 2] = 0;
    queue.push(QueueEntry{dist: 0, pos: (0, (width - 1) / 2)});
    run_mundane_djikstra(map, &mut dist, &mut queue);

    let top_right = dist[(height - 1) / 2][width - 1];
    let top_bottom = dist[height - 1][(width - 1) / 2];

    dist = vec![vec![usize::MAX; width]; height];
    dist[(height - 1) / 2][width - 1] = 0;
    queue.push(QueueEntry{dist: 0, pos: ((height - 1) / 2, width - 1)});
    run_mundane_djikstra(map, &mut dist, &mut queue);

    let right_bottom = dist[height - 1][(width - 1) / 2];

    // propagatge
    res[Side::Left as usize][Side::Top as usize] = left_top;
    res[Side::Left as usize][Side::Right as usize] = left_right;
    res[Side::Left as usize][Side::Bottom as usize] = left_bottom;

    res[Side::Top as usize][Side::Right as usize] = top_right;
    res[Side::Top as usize][Side::Bottom as usize] = top_bottom;
    res[Side::Top as usize][Side::Left as usize] = left_top;

    res[Side::Right as usize][Side::Bottom as usize] = right_bottom;
    res[Side::Right as usize][Side::Left as usize] = left_right;
    res[Side::Right as usize][Side::Top as usize] = top_right;

    res[Side::Bottom as usize][Side::Left as usize] = left_bottom;
    res[Side::Bottom as usize][Side::Top as usize] = top_bottom;
    res[Side::Bottom as usize][Side::Right as usize] = right_bottom;

    res
}

fn apply_correction(res: &mut [[usize; 4]; 4]) {
    for row in res.iter_mut() {
        for el in row.iter_mut() {
            if *el == usize::MAX {
                continue;
            }

            *el -= 1;
        }
    }
}

fn run_recursive_djikstra(rooms: &Vec<Room>, dist: &mut Vec<Vec<usize>>, queue: &mut BinaryHeap<QueueEntry>, cc: char) {
    let croom = rooms.iter().find(|e| e.id == cc).unwrap();
    while !queue.is_empty() {
        let u = queue.pop().unwrap();

        let upos = u.pos;
        let d = dist[upos.0][upos.1];

        if u.dist > d {
            continue;
        }

        // get peroper pathing
        let mut neighbors = Vec::<((usize, usize), usize)>::new();
        if upos.0 % 2 == 1 {
            // sideways connection
            // restore original graph left and right chars
            let rowi = (upos.0 - 1) / 2;
            let left_coli = upos.1.wrapping_sub(1);
            let right_coli = upos.1;

            if let Some(left_char) = croom.recursive_map[rowi].get(left_coli) {
                let rpaths = rooms.iter().find(|e| e.id == *left_char).unwrap().calculated_maps.last().unwrap();

                neighbors.push(((upos.0, upos.1-1), rpaths[Side::Right as usize][Side::Left as usize]));
                neighbors.push(((upos.0-1, upos.1-1), rpaths[Side::Right as usize][Side::Top as usize]));
                neighbors.push(((upos.0+1, upos.1-1), rpaths[Side::Right as usize][Side::Bottom as usize]));
            }
            if let Some(right_char) = croom.recursive_map[rowi].get(right_coli) {
                let rpaths = rooms.iter().find(|e| e.id == *right_char).unwrap().calculated_maps.last().unwrap();

                neighbors.push(((upos.0, upos.1+1), rpaths[Side::Left as usize][Side::Right as usize]));
                neighbors.push(((upos.0-1, upos.1), rpaths[Side::Left as usize][Side::Top as usize]));
                neighbors.push(((upos.0+1, upos.1), rpaths[Side::Left as usize][Side::Bottom as usize]));
            }
        } else {
            // vertical connection
            // restore original graph top and bottom chars
            let coli = upos.1;
            let top_row = upos.0.checked_sub(2).and_then(|row| croom.recursive_map.get(row / 2));
            let bottom_rowi = (upos.0) / 2;

            if let Some(top_char_row) = top_row {
                let top_char = top_char_row[coli];
                let rpaths = rooms.iter().find(|e| e.id == top_char).unwrap().calculated_maps.last().unwrap();

                neighbors.push(((upos.0-1, upos.1), rpaths[Side::Bottom as usize][Side::Left as usize]));
                neighbors.push(((upos.0-2, upos.1), rpaths[Side::Bottom as usize][Side::Top as usize]));
                neighbors.push(((upos.0-1, upos.1+1), rpaths[Side::Bottom as usize][Side::Right as usize]));
            }
            if let Some(bottom_char_row) = croom.recursive_map.get(bottom_rowi) {
                let bottom_char = bottom_char_row[coli];
                let rpaths = rooms.iter().find(|e| e.id == bottom_char).unwrap().calculated_maps.last().unwrap();

                neighbors.push(((upos.0+1, upos.1+1), rpaths[Side::Top as usize][Side::Right as usize]));
                neighbors.push(((upos.0+2, upos.1), rpaths[Side::Top as usize][Side::Bottom as usize]));
                neighbors.push(((upos.0+1, upos.1), rpaths[Side::Top as usize][Side::Left as usize]));
            }
        }
        neighbors.retain(|e| e.1 != usize::MAX);

        for (npos, room_distance) in neighbors {
            let next_dist = d.saturating_add(room_distance).saturating_add(1);
            if next_dist < dist[npos.0][npos.1] {
                dist[npos.0][npos.1] = next_dist;
                queue.push(QueueEntry { dist: next_dist, pos: npos });
            }
        }
    }
}

fn resolve_recursion(room: &mut Room, rooms: &Vec<Room>) {
    let rmap = &room.recursive_map;
    let height = rmap.len();
    let width = rmap[0].len();

    let mut res = [[usize::MAX; 4]; 4];
    let dist_height = 2*height + 1;
    let dist_width = width + 1;
    let mut dist = vec![vec![usize::MAX; dist_width]; dist_height];

    let mut queue: BinaryHeap<QueueEntry> = BinaryHeap::new();

    dist[(dist_height - 1) / 2][0] = 0;
    queue.push(QueueEntry{dist: 0, pos: ((dist_height - 1) / 2, 0)});
    run_recursive_djikstra(rooms, &mut dist, &mut queue, room.id);

    let left_top = dist[0][(dist_width - 2) / 2];
    let left_right = dist[(dist_height - 1) / 2][dist_width - 1];
    let left_bottom = dist[dist_height - 1][(dist_width - 2) / 2];

    dist = vec![vec![usize::MAX; dist_width]; dist_height];
    dist[0][(dist_width - 2) / 2] = 0;
    queue.push(QueueEntry{dist: 0, pos: (0, (dist_width - 2) / 2)});
    run_recursive_djikstra(rooms, &mut dist, &mut queue, room.id);

    let top_right = dist[(dist_height - 1) / 2][dist_width - 1];
    let top_bottom = dist[dist_height - 1][(dist_width - 2) / 2];

    dist = vec![vec![usize::MAX; dist_width]; dist_height];
    dist[(dist_height - 1) / 2][dist_width - 1] = 0;
    queue.push(QueueEntry{dist: 0, pos: ((dist_height - 1) / 2, dist_width - 1)});
    run_recursive_djikstra(rooms, &mut dist, &mut queue, room.id);

    let right_bottom = dist[dist_height - 1][(dist_width - 2) / 2];

    // propagatge
    res[Side::Left as usize][Side::Top as usize] = left_top;
    res[Side::Left as usize][Side::Right as usize] = left_right;
    res[Side::Left as usize][Side::Bottom as usize] = left_bottom;

    res[Side::Top as usize][Side::Right as usize] = top_right;
    res[Side::Top as usize][Side::Bottom as usize] = top_bottom;
    res[Side::Top as usize][Side::Left as usize] = left_top;

    res[Side::Right as usize][Side::Bottom as usize] = right_bottom;
    res[Side::Right as usize][Side::Left as usize] = left_right;
    res[Side::Right as usize][Side::Top as usize] = top_right;

    res[Side::Bottom as usize][Side::Left as usize] = left_bottom;
    res[Side::Bottom as usize][Side::Top as usize] = top_bottom;
    res[Side::Bottom as usize][Side::Right as usize] = right_bottom;

    apply_correction(&mut res);
    room.calculated_maps.push(res);
}

fn solution(input: String) -> Option<String> {
    let mut raw_rooms = parse(input);
    let mut rooms = raw_rooms
        .drain(..)
        .map(|e| Room {
            id: e.id,
            recursive_map: e.recursive_map,
            calculated_maps: vec![resolve_mundane(&e.mundane_map)],
        })
        .collect::<Vec<_>>();

    for _ in 0..8 {
        // recursively resolve
        let ro_rooms = rooms.clone();

        for room in rooms.iter_mut() {
            resolve_recursion(room, &ro_rooms);
        }
    }

    let ro_rooms = rooms.clone();
    resolve_recursion(rooms.iter_mut().find(|e| e.id == 'T').unwrap(), &ro_rooms);

    let distance = rooms.iter().find(|e| e.id == 'T').unwrap().calculated_maps.last().unwrap()[Side::Left as usize][Side::Right as usize];
    Some(format!("{distance}"))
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
