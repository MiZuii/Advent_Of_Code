use std::fs::File;
use std::io::Read;

fn solution(input: String) -> Option<u64> {
    let mut final_res: u64 = 0;

    for line in input.lines() {
        let raw_barcode = line.trim().chars();

        let mut res: u64 = raw_barcode.clone().count() as u64;
        for cycle_len in 1..raw_barcode.clone().count() {
            let mut bc: Vec<char> = Vec::<char>::new();
            for _ in 0..cycle_len {
                bc.push('?')
            }

            let mut valid_cycle = true;
            for i in 0..raw_barcode.clone().count() {
                let raw_char = raw_barcode.clone().nth(i).unwrap();
                let cycle_char = bc[i % cycle_len];

                if cycle_char == '?' {
                    bc[i % cycle_len] = raw_char;
                    continue;
                } else if raw_char == '?' {
                    continue;
                } else if cycle_char != raw_char {
                    valid_cycle = false;
                    break;
                }
            }

            if valid_cycle {
                res = cycle_len as u64;
                break;
            }
        }

        final_res += res;
    }

    Some(final_res)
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
