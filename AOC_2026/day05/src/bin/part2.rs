use std::fmt::Octal;
use std::fs::File;
use std::io::Read;
use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Append { num: u32 },
    Multiply { num: u32 },
    Divide { by: u32 },
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let Some(start) = value.find('[') else {
            return Err("Cannot find [".into());
        };

        let Some(end) = value.find(']') else {
            return Err("Cannot find ]".into());
        };

        if start + 1 >= end {
            return Err("Empty button description".into());
        }

        let chrs: Vec<char> = value.chars().collect();

        if end - start == 2 {
            // append button
            let conversion: Option<u32> = chrs.get(start+1).copied().unwrap().to_digit(10);
            match conversion {
                Some(number) => {
                    return Ok(Button::Append { num: number });
                }
                None => {
                    return Err(format!("Failed append button conversion from {value}").into());
                }
            }
        } else if end - start == 3 {
            // mult or divide
            let conversion: Option<u32> = chrs.get(start+2).copied().unwrap().to_digit(10);
            let num ;
            match conversion {
                Some(number) => {
                    num = number;
                }
                None => {
                    return Err(
                        format!("Failed multiplication or division button number conversion from {value}")
                            .into(),
                    );
                }
            }

            if *chrs.get(start+1).unwrap() == '*' {
                return Ok(Button::Multiply { num: num });
            } else if *chrs.get(start+1).unwrap() == '/' {
                return Ok(Button::Divide { by: num });
            } else {
                return Err(
                    format!("Invalid char - expected multiplication or division from {value}").into(),
                );
            }
        } else if end - start == 4 {
            // octal
            if &value[start + 1..end] == "oct" {
                return Ok(Button::Octal);
            } else {
                return Err(format!("Invalid octal substring found from {value}").into());
            }
        } else if end - start == 5 {
            if &value[start + 1..end] == "bksp" {
                return Ok(Button::Backspace);
            } else if &value[start + 2..end - 1] == "->" {
                // replace button
                return Ok(Button::Replace {
                    from: chrs.get(start+1).copied().unwrap(),
                    to: chrs.get(start+4).copied().unwrap(),
                });
            } else {
                return Err(format!("Invalid subscring found from {value}").into());
            }
        }

        return Err(format!("Invalid button string length of {value}").into());
    }
}

struct ButtonSet {
    buttons: Vec<Button>,
}

impl TryFrom<&str> for ButtonSet {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut bs = ButtonSet {
            buttons: Vec::<Button>::new(),
        };
        bs.buttons = value
            .split(' ')
            .map(Button::try_from)
            .collect::<Result<Vec<Button>, String>>()?;
        return Ok(bs);
    }
}

trait ButtonApplicable {
    fn click(&self, bt: &Button) -> Self;
}

impl ButtonApplicable for u32 {
    fn click(&self, bt: &Button) -> Self {
        match bt {
            Button::Append { num } => {
                if *self == 0 {
                    return *num;
                }

                return *self*10 + *num;
            },
            Button::Multiply { num } => {
                return *self * *num;
            },
            Button::Divide { by } => {
                return *self / *by;
            },
            Button::Replace { from, to } => {
                return self.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap();
            },
            Button::Backspace => {
                if *self == 0 {
                    return 0;
                }

                return *self / 10;
            },
            Button::Octal => {
                return format!("{self:o}").parse().unwrap();
            }
        }
    }
}

fn solution(input: String) -> Option<u32> {
    let bs: ButtonSet = input.as_str().try_into().unwrap();
    let mut state = HashSet::<u32>::new();
    state.insert(0);

    for _ in 0.. {
        let mut next_state = HashSet::<u32>::new();

        for bt in &bs.buttons {
            for st in &state {
                let nn = st.click(bt);
                if nn < 10000 {
                    next_state.insert(st.click(bt));
                }
            }
        }

        let prev_len = state.len();
        state.extend(next_state.iter().copied());

        if prev_len == state.len() {
            break;
        }
    }

    Some(state.iter().sum())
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
