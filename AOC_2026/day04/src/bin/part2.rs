use std::fs::File;
use std::io::Read;

fn solution(input: String) -> Option<u64> {
    let line = input.replace('\n', "");
    let raw_barcode = line.trim();
    let barcode_len = raw_barcode.len();

    let mut res: u64 = barcode_len as u64;
    for cycle_len in 1..barcode_len {
        let mut bc = vec!['?'; cycle_len];
        let mut valid_cycle = true;

        for (i, raw_char) in raw_barcode.chars().enumerate() {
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
