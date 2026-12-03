use std::fs::File;
use std::io::Read;

fn index_to_cords(idx: usize, map: &Vec::<Vec::<bool>>) -> (usize, usize) {
    let y: usize = idx / map.last().unwrap().len();
    let x: usize = idx % map.last().unwrap().len();
    (y, x)
}

fn point_in_bounds(y: i64, x: i64, map: &Vec::<Vec::<bool>>) -> bool {
    if y >= 0 &&
       y < map.len() as i64 &&
       x >= 0 &&
       x < map.last().unwrap().len() as i64 {
        return true;
    }
    false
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
            for yshift in y..map.len() {
                if !map[yshift][xshift] {
                    continue;
                }
                let vy = yshift as i64 - y as i64;
                let vx = xshift as i64 - x as i64;
                let p1y = y as i64 - vx as i64;
                let p1x = x as i64 + vy as i64;
                let p2y = yshift as i64 - vx as i64;
                let p2x = xshift as i64 + vy as i64;
                // println!("xy {x} {y}  shifted {xshift} {yshift}  p1 {p1x} {p1y}   p2 {p2x} {p2y}");
                if point_in_bounds(p1y, p1x, &map) && point_in_bounds(p2y, p2x, &map) && map[p1y as usize][p1x as usize] && map[p2y as usize][p2x as usize] {
                    res += 1;
                }
            }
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
