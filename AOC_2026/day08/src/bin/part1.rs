use std::fs::File;
use std::io::Read;

fn extend_until(mut state: String, until: usize) -> String {
    let mut n: usize = 0;
    loop {
        let part: String = state.as_str()[n..n+n+1].chars().rev().collect();
        state.push_str(&part);

        if state.len() >= until {
            break;
        }
        n += 1;
    }
    state
}

fn solution(input: String) -> Option<String> {
    let mut it = input.lines();
    let seed: String = it.next().unwrap().split_once(' ').unwrap().1.into();
    let start: usize = it.next().unwrap().split_once(':').unwrap().1.trim().parse::<u32>().unwrap() as usize;
    let length: usize = it.next().unwrap().split_once(':').unwrap().1.trim().parse::<u32>().unwrap() as usize;

    let ext_pw = extend_until(seed, start+length);

    Some(ext_pw.as_str()[start-1..(start+length-1)].into())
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
