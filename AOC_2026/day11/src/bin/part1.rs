use std::fs::File;
use std::io::Read;

fn solution(input: String) -> Option<String> {
    let mut acc: i128 = 2026;

    for instruction in input.lines() {
        if instruction.contains("if") {
            let condition = instruction.split_once('f').unwrap().1;
            let condition_num = condition
                .split(' ')
                .last()
                .unwrap()
                .parse::<i128>()
                .unwrap();
            if condition.contains('<') {
                if acc >= condition_num {
                    continue;
                }
            } else {
                if acc <= condition_num {
                    continue;
                }
            }
        }

        // perform the instruction
        if instruction.contains('+') {
            let tmp = instruction
                .split(' ')
                .nth(4)
                .unwrap()
                .parse::<i128>()
                .unwrap();
            acc += tmp;
        } else {
            let tmp = instruction
                .split(' ')
                .nth(2)
                .unwrap()
                .parse::<i128>()
                .unwrap();
            acc = tmp - acc;
        }
    }

    Some(format!("{acc}"))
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
