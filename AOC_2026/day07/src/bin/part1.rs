use std::fs::File;
use std::io::Read;

use std::collections::HashMap;
use std::str::Lines;

struct ChainedRelation {
    chain: Vec<String>
}

type Points = HashMap<String, (i64, i64)>;
type Vectors = HashMap<String, (String, (i64, i64))>;
type Relations = HashMap<(String, String), String>;

fn parse_coords(input: &str) -> (i64, i64) {
    let splt = input.split_once(',').unwrap();
    (splt.0.parse().unwrap(), splt.1.parse().unwrap())
}

fn reverse(pt: (i64, i64)) -> (i64, i64) {
    (-pt.0, -pt.1)
}

fn parse(input: Lines, points: &mut Points, vectors: &mut Vectors, relations: &mut Relations) {
    for line in input {
        let tokens: Vec<&str> = line.split(' ').collect();
        if tokens[2] == "at" {
            points.insert(tokens[0].into(), parse_coords(tokens[3]));
        } else if tokens[3] == "from" {
            vectors.insert(tokens[4].into(), (
                tokens[0].into(),
                parse_coords(tokens[2])
            ));
            vectors.insert(tokens[0].into(), (
                tokens[4].into(),
                reverse(parse_coords(tokens[2]))
            ));
        } else {
            relations.insert((
                tokens[3].into(),
                tokens[5].into()
            ), tokens[0].into());
        }
    }
}

fn solution (input: String) -> Option<String> {
    let mut pts: Points = HashMap::new();
    let mut vct: Vectors = HashMap::new();
    let mut rel: Relations = HashMap::new();
    parse(input.lines(), &mut pts, &mut vct, &mut rel);

    loop {
        let new_vct_points: Vec<_> = pts
            .iter()
            .filter_map(|(p, c)| {
                if vct.contains_key(p) {
                    let (np, v) = vct.remove(p).unwrap();
                    return Some((np, (c.0 + v.0, c.1 + v.1)));
                }
                None
            })
            .collect();
        pts.extend(new_vct_points);

        
        rel = rel
            .iter()
            .filter_map(|((a, b), np)| {
                if !pts.contains_key(a) || !pts.contains_key(b) {
                    return Some(((a.clone(), b.clone()), np.clone()));
                }
                
                let ap = pts[a];
                let bp = pts[b];
                pts.insert(np.clone(), ((bp.0+ap.0)/2, (bp.1+ap.1)/2));

                None
            })
            .collect();

        if pts.contains_key("SHOVEL") {
            break;
        }
    }

    Some(format!("{},{}", pts["SHOVEL"].0, pts["SHOVEL"].1))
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
