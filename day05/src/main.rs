use std::{collections::HashSet, fs, os::unix::process, vec};

use regex::Regex;

#[derive(Clone)]
#[derive(Copy)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Transform(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn new(button: &str) -> Option<Self> {
        let re = Regex::new(r"^\[(\d+\->|[\*|\/]?)(\d+|bksp|oct|\*)\]$").unwrap();

        if let Some((_, [op, num])) = re.captures_iter(button).map(|c| c.extract()).next() {
            if op.is_empty() {
                return match num {
                    "bksp" => Some(Button::Backspace),
                    "oct" => Some(Button::Octal),
                    _ => match num.parse::<usize>() {
                        Ok(val) => Some(Button::Number(val)),
                        Err(_) => None,
                    }
                };
            } else {
                if let Ok(num) = num.parse::<usize>() {
                    let from_str: String = op.chars().filter(|c| c.is_ascii_digit()).collect();
                    let mut from: usize = 0;
                    if let Ok(val) = from_str.parse::<usize>() {
                        from = val;
                    }

                    return match op.chars().filter(|c| !c.is_ascii_digit()).collect::<String>().as_str() {
                        "/" => Some(Button::Divide(num)),
                        "*" => Some(Button::Multiply(num)),
                        "->" => Some(Button::Transform(from, num)),
                        _ => None,
                    };
                }
            }
        }

        None
    }

    fn press(&self, input: &str) -> Option<String> {
        match self {
            Button::Number(n) => input.eq("0")
                .then(|| n.to_string())
                .or(Some(format!("{input}{n}"))),
            Button::Multiply(n) => match input.parse::<usize>() {
                Ok(val) => Some((val * n).to_string()),
                Err(_) => None,
            }
            Button::Divide(n) => match input.parse::<usize>() {
                Ok(val) => Some((val / n).to_string()),
                Err(_) => None,
            }
            Button::Transform(n, m) => Some(input.replace(n.to_string().as_str(), m.to_string().as_str())),
            Button::Octal => match input.parse::<usize>() {
                Ok(val) => Some(format!("{val:o}")),
                Err(_) => None,
            }
            Button::Backspace => match input.len() {
                1 => Some("0".to_string()),
                _ => Some(input[..input.len()-1].to_string()),
            }
        }
    }
}

fn sequence(input: &str, buttons: Vec<Button>) -> Option<String> {
    if buttons.is_empty() {
        return Some("0".to_string());
    }

    let mut ret: Option<String> = Some(input.to_owned().to_string());

    for b in buttons {
        if ret.is_none() {
            break;
        }

        if let val = b.press(ret.clone().unwrap().as_str()) && val.iter().len() <= 4 {
            ret = b.press(ret.unwrap().as_str());
        }
    }

    ret
}

fn part_one(
    buttons: &[Button],
    out: &mut HashSet<String>,
    input: Vec<Button>,
    depth: usize 
) -> Vec<Button> {
    let mut partial: Vec<Button> = vec![];

    if depth > 0 {
        for &b in buttons.iter() {
            partial = input.clone();
            partial.push(b);

            let mut to_add = part_one(buttons, out, partial.clone(), depth - 1);
            partial.append(&mut to_add);

            if partial.len() <= 3 {
                out.insert(sequence("0", partial.clone()).unwrap());
            }
        }
    }

    partial
}

fn part_two(buttons: &[Button], out: &mut HashSet<String>, input: String) {
    if input.len() > 4 || out.contains(&input) {
        return;
    }

    out.insert(input.clone());

    for b in buttons {
        let new_input = b.press(&input).unwrap();
        if new_input == input {
            continue;
        }

        part_two(buttons, out, new_input);
    }
}

fn main() -> anyhow::Result<()> {
    let input = &fs::read_to_string("./res/input.txt")?;
    let input = input.trim();

    let buttons: Vec<Button> = input.split(" ")
        .map(|b| Button::new(b).unwrap())
        .collect();

    let mut set: HashSet<String> = HashSet::new();
    set.insert("0".to_string());

    let seq: Vec<Button> = vec![];
    part_one(&buttons, &mut set, seq, 3);

    println!("Part 1: {}", set.iter().to_owned().map(|x| x.parse::<usize>().unwrap()).sum::<usize>());

    set = HashSet::new();
    part_two(&buttons, &mut set, "0".to_string());

    println!("Part 2: {}", set.iter().to_owned().map(|x| x.parse::<usize>().unwrap()).sum::<usize>());

    Ok(())
}
