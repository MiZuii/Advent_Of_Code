use std::fs::File;
use std::io::Read;
use std::collections::BTreeMap;

fn solution(input: String) -> Option<usize> {
    let mut pos: char = 'r';
    let mut posmap: BTreeMap<(char, char), usize> = BTreeMap::new();

    // map preprocessing
    let fields = ['r', 'o', 'y', 'g', 'b', 'v'];
    for (base_shift, startf) in fields.iter().enumerate() {
        for (end_shift, endf) in fields.iter().enumerate() {
            let mut step = (end_shift + 6 - base_shift) % 6;
            if step == 0 {
                step = 6;
            }
            posmap.insert((*startf, *endf), step);
        }
    }

    let mut res: usize = 0;
    for i in 0..input.len() {
        let Some(next_char) = input.chars().nth(i) else {
            panic!("char retrival failed")
        };
        res += posmap[&(pos, next_char)];
        pos = next_char;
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
