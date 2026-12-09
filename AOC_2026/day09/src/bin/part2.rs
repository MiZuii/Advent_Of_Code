use std::fs::File;
use std::io::Read;

// fn print_circut(circut: &Vec<Vec<char>>) {
//     for row in circut {
//         for chr in row {
//             print!("{chr}");
//         }
//         print!("\n");
//     }
// }

// fn print_visited(circut: &Vec<Vec<bool>>) {
//     for row in circut {
//         for bl in row {
//             if *bl {
//                 print!("#");
//             } else {
//                 print!(".");
//             }
//         }
//         print!("\n");
//     }
// }

fn parse(input: String) -> Vec<Vec<char>> {
    let mut res = Vec::<Vec<char>>::new();
    for line in input.lines() {
        res.push(line.chars().collect());
    }
    res
}

fn hash_char(chr: char) -> usize {
    if chr == '|' {
        return 2;
    } else if chr == '-' {
        return 3;
    } else if chr == 'F' {
        return 5;
    } else if chr == '7' {
        return 7;
    } else if chr == 'L' {
        return 11;
    } else if chr == 'J' {
        return 13;
    }
    0
}

fn hash(circut: &Vec<Vec<char>>) -> usize {
    let circut_height = circut.len();
    let circut_width = circut[0].len();
    let mut res: usize = 0;
    for rowi in 0..circut_height {
        for coli in 0..circut_width {
            let chash = hash_char(circut[rowi][coli]);
            res += chash*(1 + rowi + coli*1000)
        }
    }
    res
}

fn get_possible_chars(rowi: &usize, coli: &usize, circut: &Vec<Vec<char>>) -> Vec<char> {
    let up_row = circut.get(rowi.wrapping_sub(1));
    let mut opt_up: Option<&char> = None;
    if let Some(ur) = up_row {
        opt_up = ur.get(*coli);
    }

    let down_row = circut.get(rowi + 1);
    let mut opt_down: Option<&char> = None;
    if let Some(dr) = down_row {
        opt_down = dr.get(*coli);
    }

    let opt_left = circut.get(*rowi).unwrap().get(coli.wrapping_sub(1));
    let opt_right = circut.get(*rowi).unwrap().get(coli + 1);

    let mut up: bool = false;
    let mut rup: bool = false;
    if let Some(up_char) = opt_up {
        if *up_char == 'F' || *up_char == '7' || *up_char == '|' || *up_char == '.' {
            up = true;
            if *up_char != '.' {
                rup = true;
            }
        }
    }

    let mut down: bool = false;
    let mut rdown: bool = false;
    if let Some(down_char) = opt_down {
        if *down_char == 'L' || *down_char == 'J' || *down_char == '|' || *down_char == '.' {
            down = true;
            if *down_char != '.' {
                rdown = true;
            }
        }
    }

    let mut left: bool = false;
    let mut rleft: bool = false;
    if let Some(left_char) = opt_left {
        if *left_char == 'F' || *left_char == 'L' || *left_char == '-' || *left_char == '.' {
            left = true;
            if *left_char != '.' {
                rleft = true;
            }
        }
    }

    let mut right: bool = false;
    let mut rright: bool = false;
    if let Some(right_char) = opt_right {
        if *right_char == '7' || *right_char == 'J' || *right_char == '-' || *right_char == '.' {
            right = true;
            if *right_char != '.' {
                rright = true;
            }
        }
    }
    let mut rtrue_cnt = 0;
    if rup {
        rtrue_cnt += 1;
    }
    if rdown {
        rtrue_cnt += 1;
    }
    if rleft {
        rtrue_cnt += 1;
    }
    if rright {
        rtrue_cnt += 1;
    }

    let mut res = Vec::<char>::new();

    if rtrue_cnt == 4 || rtrue_cnt == 3 {
        return res;
    }
    if rtrue_cnt == 2 {
        // only one char possible
        if rup && rdown {
            return vec!['|'];
        } else if rleft && rright {
            return vec!['-'];
        } else if rup && rleft {
            return vec!['J'];
        } else if rup && rright {
            return vec!['L'];
        } else if rdown && rleft {
            return vec!['7'];
        } else if rdown && rright {
            return vec!['F'];
        }
    } else if rtrue_cnt == 1 {
        if up && left && (rup || rleft) {
            res.push('J');
        }
        if up && right && (rup || rright) {
            res.push('L');
        }
        if down && left && (rdown || rleft) {
            res.push('7');
        }
        if down && right && (rdown || rright) {
            res.push('F');
        }
        if up && down && (rup || rdown) {
            res.push('|');
        }
        if left && right && (rleft || rright) {
            res.push('-');
        }
        return res;
    } else {
        if up && down {
            res.push('|');
        }
        if left && right {
            res.push('-');
        }
        if up && left {
            res.push('J');
        }
        if up && right {
            res.push('L');
        }
        if down && left {
            res.push('7');
        }
        if down && right {
            res.push('F');
        }
        return res;
    }

    unreachable!()
}

fn fill(circut: &mut Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>) {
    let circut_height = circut.len();
    let circut_width = circut[0].len();
    let mut depth = 0;
    'mainloop: loop {
        let mut changed = false;
        for rowi in 0..circut_height {
            for coli in 0..circut_width {
                if circut[rowi][coli] == '.' {
                    changed = fill_singular(rowi, coli, circut, depth, visited);
                }
            }
        }

        if !changed {
            for rowi in 0..circut_height {
                for coli in 0..circut_width {
                    if circut[rowi][coli] == '.' {
                        depth += 1;
                        continue 'mainloop;
                    }
                }
            }

            // no . found in circut
            break;
        }
    }
}

fn fill_singular(rowi: usize, coli: usize, circut: &mut Vec<Vec<char>>, depth: usize, visited: &mut Vec<Vec<bool>>) -> bool {
    // assumes given  position is a .
    let possible_chars = get_possible_chars(&rowi, &coli, circut);
    if possible_chars.is_empty() {
        return false;
    }

    if possible_chars.len() == 1 {
        circut[rowi][coli] = possible_chars[0];
        return true;
    }

    if depth == 0 {
        // this is a no dfs fill
        return false;
    }

    // do a depth based dfs fill
    let search_results = possible_chars
        .iter()
        .map(|entry| {
            circut[rowi][coli] = *entry;
            let res = dfs(rowi, coli, circut, visited, depth); // returns true if insertion is invalid
            circut[rowi][coli] = '.';
            (res, *entry)
        })
        .collect::<Vec<(bool, char)>>();

    let matches = search_results.iter().filter(|x| !x.0).collect::<Vec<&(bool, char)>>();
    if matches.len() == 1 {
        // there is only one valid solution => set it
        circut[rowi][coli] = matches[0].1;
        return true;
    }

    false
}

fn get_shifts_for_char(chr: &char) -> [(isize, isize); 2] {
    if *chr == '|' {
        return [(1, 0), (-1, 0)];
    } else if *chr == '-' {
        return [(0, 1), (0, -1)];
    } else if *chr == 'F' {
        return [(1, 0), (0, 1)];
    } else if *chr == '7' {
        return [(1, 0), (0, -1)];
    } else if *chr == 'L' {
        return [(-1, 0), (0, 1)];
    } else if *chr == 'J' {
        return [(-1, 0), (0, -1)];
    }

    unreachable!()
}

fn follow(rowi: &usize, coli: &usize, circut: &Vec<Vec<char>>, visited: &Vec<Vec<bool>>) -> Option<(usize, usize)> {
    let cc: &char = &circut[*rowi][*coli];

    for shifts in get_shifts_for_char(cc) {
        if !visited[rowi.wrapping_add_signed(shifts.0)][coli.wrapping_add_signed(shifts.1)] {
            return Some((rowi.wrapping_add_signed(shifts.0), coli.wrapping_add_signed(shifts.1)));
        }
    }
    None
}

fn dfs(rowi: usize, coli: usize, circut: &mut Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>, depth: usize) -> bool {
    visited[rowi][coli] = true;
    let res = _dfs(rowi, coli, circut, visited, depth);
    visited[rowi][coli] = false;
    
    res
}

fn _dfs(rowi: usize, coli: usize, circut: &mut Vec<Vec<char>>, visited: &mut Vec<Vec<bool>>, depth: usize) -> bool {
    if depth == 0 {
        return false
    }

    let cc = circut[rowi][coli];
    if cc == '.' {
        let possibilities = get_possible_chars(&rowi, &coli, &circut);
        if possibilities.is_empty() {
            return true;
        }

        if possibilities.len() == 1 {
            // this is not a branch thus does not reduce depth
            circut[rowi][coli] = possibilities[0];
            let res = dfs(rowi, coli, circut, visited, depth);
            circut[rowi][coli] = '.';
            return res;
        }

        let mut res = false;
        for possibility in possibilities {
            circut[rowi][coli] = possibility;
            let recursion_res = dfs(rowi, coli, circut, visited, depth-1);
            circut[rowi][coli] = '.';
            
            res |= recursion_res;
        }

        res
    } else {
        let follow_res = follow(&rowi, &coli, circut, visited);
        match follow_res {
            None => {
                // follow returned None which means a cycle was found
                for row in circut {
                    for chr in row {
                        if *chr == '.' {
                            // this is not the final cycle
                            return true;
                        }
                    }
                }
                return false;
            },
            Some((next_rowi, next_coli)) => {
                // recurse
                return dfs(next_rowi, next_coli, circut, visited, depth); // recursion on simple follow is not counted as reduction of depth
            }
        }
    }
}

fn solution(input: String) -> Option<String> {
    let mut circut = parse(input);
    let mut visited: Vec<Vec<bool>> = vec![vec![false; circut[0].len()]; circut.len()];
    
    fill(&mut circut, &mut visited);

    Some(format!("{}", hash(&circut)))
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
