use std::io::BufRead;

fn reduce_pattern(pattern: &str, check: &str) -> Option<String> {
    let mut ret: Vec<char> = vec!['?'; pattern.len()];

    for (i, c) in pattern.chars().enumerate() {
        if c != '?' && check.chars().nth(i)? != '?' && c != check.chars().nth(i)? {
            return None;
        }

        if c == '?' {
            ret[i] = check.chars().nth(i)?;
        }

        if c == check.chars().nth(i)? || check.chars().nth(i)? == '?' {
            ret[i] = c;
        }
    }

    Some(ret.iter().collect::<String>())
}

fn calculate_cost(code: String) -> usize {
    for len in 1..=code.len() {
        let mut pattern: String = code[..len].to_string();

        let mut found: bool = true;
        for c in code[len..].chars().collect::<Vec<char>>().chunks(len) {
            let mut check = c.to_vec();
            check.resize(len, '?');
            if let Some(val) = reduce_pattern(&pattern, &check.iter().collect::<String>()) {
                pattern = val;
            } else {
                found = false;
                break;
            }
        }

        if found {
            return len;
        }
    }

    1
}

fn main() -> anyhow::Result<()> {
    let mut codes: Vec<String> = vec![];

    for maybe_line in std::io::BufReader::new(std::fs::File::open("./res/input.txt")?).lines() {
        let line = maybe_line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        codes.push(line.to_string());
    }

    let cost: usize = codes.iter()
        .map(|c| calculate_cost(c.to_string()))
        .reduce(|acc, c| acc + c).unwrap();

    println!("Cost: {cost}");

    let cost: usize = calculate_cost(codes.join(""));
    println!("Cost: {cost}");

    Ok(())
}
