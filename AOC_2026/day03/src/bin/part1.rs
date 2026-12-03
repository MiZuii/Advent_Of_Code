use std::fs::File;
use std::io::Read;

fn index_to_cords(idx: usize, map: &Vec::<Vec::<bool>>) -> (usize, usize) {
    let y: usize = idx / map.last().unwrap().len();
    let x: usize = idx % map.last().unwrap().len();
    (y, x)
}

fn solution(input: String) -> Option<u64> {
    let mut map = Vec::<Vec::<bool>>::new();
    for line in input.lines() {
        map.push(Vec::<bool>::new());
        for chr in line.chars() {
            if chr == '#' {
                map.last_mut().unwrap().push(true);
            } else if chr == '.' {
                map.last_mut().unwrap().push(false);
            }
        }
    }

    let mut res: u64 = 0;

    for i in 0..map.len()*map.last().unwrap().len() {
        let (y, x) = index_to_cords(i, &map);
        if !map[y][x] {
            continue;
        }

        for xshift in x+1..map.last().unwrap().len() {
            let yshift = y + xshift - x;
            if yshift >= map.len() || !map[y][xshift] || !map[yshift][x] || !map[yshift][xshift] {
                continue;
            }

            res += 1;
        }
    }

    Some(res)
}

fn main() {
    let mut f: File = File::open("input.txt").expect("Failed to open input file");
    let mut si: String = String::new();
    let _ = f.read_to_string(&mut si).expect("Failed to read input");

    let res = solution(si.into());
    match res {
        Some(answer) => { println!("{answer}"); }
        None => { println!("answer not returned!"); }
    }
}
