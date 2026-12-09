use std::fs::File;
use std::io::Read;

fn parse(input: String) -> Vec<Vec<char>> {
    let mut res = Vec::<Vec<char>>::new();
    for line in input.lines() {
        res.push(line.chars().collect());
    }
    res
}

fn get_char_to_fill(rowi: usize, coli: usize, circut: &Vec<Vec<char>>) -> char {
    let up_row = circut.get(rowi.wrapping_sub(1));
    let mut opt_up: Option<&char> = None;
    if let Some(ur) = up_row {
        opt_up = ur.get(coli);
    }

    let down_row = circut.get(rowi + 1);
    let mut opt_down: Option<&char> = None;
    if let Some(dr) = down_row {
        opt_down = dr.get(coli);
    }

    let opt_left = circut.get(rowi).unwrap().get(coli.wrapping_sub(1));
    let opt_right = circut.get(rowi).unwrap().get(coli + 1);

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

    // println!("coords {rowi} {coli}");
    // println!("{up} {right} {down} {left}");

    if up && left && !down && !right {
        return 'J';
    } else if up && right && !down && !left {
        return 'L';
    } else if down && left && !up && !right {
        return '7';
    } else if down && right && !up && !left {
        return 'F';
    } else if up && down && !left && !right {
        return '|';
    } else if right && left && !up && !down {
        return '-';
    }

    if rup && rdown {
        return '|';
    } else if rleft && rright {
        return '-';
    } else if rup && rleft {
        return 'J';
    } else if rup && rright {
        return 'L';
    } else if rdown && rleft {
        return '7';
    } else if rdown && rright {
        return 'F';
    }

    '.'
}

fn fill(circut: &mut Vec<Vec<char>>) {
    let circut_height = circut.len();
    let circut_width = circut[0].len();
    loop {
        let mut changed = false;
        for rowi in 0..circut_height {
            for coli in 0..circut_width {
                if circut[rowi][coli] == '.' {
                    let ctf = get_char_to_fill(rowi, coli, &circut);
                    if ctf != '.' {
                        changed = true;
                    }
                    *circut.get_mut(rowi).unwrap().get_mut(coli).unwrap() = ctf;
                }
            }
        }

        if !changed {
            break;
        }
    }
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

fn solution(input: String) -> Option<String> {
    let mut circut = parse(input);
    fill(&mut circut);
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
