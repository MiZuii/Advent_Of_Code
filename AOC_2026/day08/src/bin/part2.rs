use std::fs::File;
use std::io::Read;

fn get_max_n(pw_max_idx: usize) -> usize {
    // this pw_max_idx must be corrected by seed length
    // (substract seed length from the variable soo that 
    // it correctly calcualtes the n without including it into calculations)
    // -> saves one addition in loop XD probably it is a 0% improvement
    for n in 1.. {
        if (1 + n)*n/2 >= pw_max_idx {
            return n;
        }
    }
    unreachable!();
}

fn revert_last_step(start: usize, n: usize, pw_len: &usize, seed_len: &usize, cnt: usize) -> (usize, usize) {
    // 1. calculate if whole password is fully contained in the last extension
    let last_idx = seed_len + (1 + n)*n/2;
    let first_idx = seed_len + n*(n-1)/2;
    
    if start < first_idx || start + pw_len >= last_idx {
        return (start, cnt); // this is the final best reduction of the start point
    }
    
    // revert the last step and recurse
    let new_start: usize = 2*n - (start - first_idx) - pw_len - 1;

    revert_last_step(new_start, get_max_n(new_start + pw_len - seed_len), pw_len, seed_len, cnt+1)
}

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
    let seed_len = seed.len();
    let raw_start: usize = it.next().unwrap().split_once(':').unwrap().1.trim().parse::<u32>().unwrap() as usize - 1;
    let length: usize = it.next().unwrap().split_once(':').unwrap().1.trim().parse::<u32>().unwrap() as usize;
    // let start_extension: usize = 0;
    let start_extension: usize = 100000000000000;

    let maxn = get_max_n(raw_start + length + start_extension - seed_len);
    let (final_start, cnt)  = revert_last_step(raw_start + start_extension, maxn, &length, &seed_len, 0);

    let res = extend_until(seed, final_start + length);

    if cnt % 2 == 0 {
        return Some(res.as_str()[final_start..(final_start+length)].into());
    }

    Some(res.as_str()[final_start..(final_start+length)].chars().rev().collect())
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
