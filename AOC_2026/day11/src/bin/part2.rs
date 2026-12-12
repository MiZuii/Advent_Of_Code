use std::fs::File;
use std::io::Read;

fn sorted_extend(accs: &mut Vec<(i128, i128)>, extension: Vec<(i128, i128)>) {

}

fn solution(input: String) -> Option<String> {
    let mut accs: Vec<(i128, i128)> = vec![(2026, 2026)];

    for instruction in input.lines().rev() {
        let inum: i128;
        if instruction.contains('+') {
            inum = instruction
                .split(' ')
                .nth(4)
                .unwrap()
                .parse::<i128>()
                .unwrap();
        } else {
            inum = instruction
                .split(' ')
                .nth(2)
                .unwrap()
                .parse::<i128>()
                .unwrap();
        }

        if instruction.contains("if") {
            let condition = instruction.split_once('f').unwrap().1;
            let condition_num = condition
                .split(' ')
                .last()
                .unwrap()
                .parse::<i128>()
                .unwrap();

            let mut copies: Vec<(i128, i128)> = Vec::new();

            let operation_type = condition.contains('<');
            let is_addition = instruction.contains('+');
            let split_pred = |curr: (i128, i128)| -> (Option<(i128, i128)>, Option<(i128, i128)>) {
                if operation_type {
                    if curr.1 < condition_num {
                        (Some(curr), None)
                    } else if curr.0 >= condition_num {
                        (None, Some(curr))
                    } else {
                        (Some((curr.0, condition_num-1)), Some((condition_num, curr.1)))
                    }
                } else {
                    if curr.0 > condition_num {
                        (Some(curr), None)
                    } else if curr.1 <= condition_num {
                        (None, Some(curr))
                    } else {
                        (Some((condition_num + 1, curr.1)), Some((curr.0, condition_num)))
                    }
                }
            };

            accs = accs.drain(..)
                .filter_map(|mut curr| {
                    let (_, to_push) = split_pred(curr);
                    if let Some(to_push) = to_push {
                        copies.push(to_push);
                    }

                    if is_addition {
                        curr.0 -= inum;
                        curr.1 -= inum;
                    } else {
                        let tmp = curr.0;
                        curr.0 = inum - curr.1;
                        curr.1 = inum - tmp;
                    }

                    // sanity check
                    let (a, _) = split_pred(curr);
                    a
                    // this checks whether the interval after transformation would normaly
                    // enter the condition. The second ignored part is the one that is outside of the condition
                    // which means it normaly wouldnt be transformed
                    // the second part (a) is kept if everything is fine but will be trimmed if the resulting
                    // interval is on top of the condition
                })
                .collect();
            if !is_addition {
                accs.reverse();
            }

            sorted_extend(&mut accs, copies);
        } else {
            // perform the instruction without any conditions

            let is_addition = instruction.contains('+');

            for curr in accs.iter_mut() {
                if is_addition {
                    curr.0 -= inum;
                    curr.1 -= inum;
                } else {
                    let tmp = curr.0;
                    curr.0 = inum - curr.1;
                    curr.1 = inum - tmp;
                }
            }

            if !is_addition {
                accs.reverse();
            }
        }
    }

    Some(format!("{:?}", accs.len()))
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
