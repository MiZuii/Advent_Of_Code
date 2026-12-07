use std::fs::File;
use std::io::Read;

use std::collections::HashMap;
use std::str::Lines;
use good_lp::*;

fn parse_coords(input: &str) -> (i32, i32) {
    let splt = input.split_once(',').unwrap();
    (splt.0.parse().unwrap(), splt.1.parse().unwrap())
}

fn get_vars(name: &str, vars: &mut HashMap<String, Variable>, problem_vars: &mut ProblemVariables) -> (Variable, Variable) {
    let var_name: String = name.into();
    // Midpoints can have fractional coordinates.
    let varx = *vars.entry((var_name.clone() + "x").into()).or_insert_with(|| {
        problem_vars.add(variable())
    });
    let vary = *vars.entry((var_name.clone() + "y").into()).or_insert_with(|| {
        problem_vars.add(variable())
    });
    (varx, vary)
}

fn parse(input: Lines, problem_vars: &mut ProblemVariables) -> (Vec<Constraint>, HashMap<String, Variable>) {
    let mut vars = HashMap::<String, Variable>::new();
    let mut constraints = Vec::new();
    for line in input {
        let tokens: Vec<&str> = line.split(' ').collect();

        if tokens[2] == "at" {
            let (varx, vary) = get_vars(tokens[0], &mut vars, problem_vars);
            let (x, y) = parse_coords(tokens[3]);
            let mut exprx = Expression::from(0);
            let mut expry = Expression::from(0);
            exprx += varx;
            expry += vary;
            constraints.push(exprx.eq(x));
            constraints.push(expry.eq(y));
        } else if tokens[3] == "from" {
            let (from_varx, from_vary) = get_vars(tokens[4], &mut vars, problem_vars);
            let (to_varx, to_vary) = get_vars(tokens[0], &mut vars, problem_vars);
            let (x, y) = parse_coords(tokens[2]);
            let mut exprx = Expression::from(0);
            let mut expry = Expression::from(0);
            exprx += from_varx + x;
            expry += from_vary + y;
            constraints.push(exprx.eq(to_varx));
            constraints.push(expry.eq(to_vary));
        } else {
            let (varx, vary) = get_vars(tokens[0], &mut vars, problem_vars);
            let (a_varx, a_vary) = get_vars(tokens[3], &mut vars, problem_vars);
            let (b_varx, b_vary) = get_vars(tokens[5], &mut vars, problem_vars);
            let mut exprx = Expression::from(0);
            let mut expry = Expression::from(0);
            exprx += a_varx + b_varx;
            expry += a_vary + b_vary;
            constraints.push(exprx.eq(2*varx));
            constraints.push(expry.eq(2*vary));
        }
    }

    (constraints, vars)
}

fn solution (input: String) -> Option<String> {
    let mut problem_vars = ProblemVariables::new();
    let (constraints, vars) = parse(input.lines(), &mut problem_vars);
    let model = problem_vars.minimise(0).using(default_solver).with_all(constraints);

    let solution = model.solve().unwrap();
    let resx = solution.value(vars["Xx"]);
    let resy = solution.value(vars["Xy"]);

    Some(format!("{},{}", resx, resy))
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
