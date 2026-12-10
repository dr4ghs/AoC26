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

fn part_one(codes: &[String]) -> u32 {
    codes.iter()
        .map(|c| calculate_cost(c.clone()))
        .reduce(|acc, c| acc + c).unwrap()
        .try_into().unwrap()
}

fn part_two(codes: &[String]) -> u32 {
    calculate_cost(codes.join("")).try_into().unwrap()
}

pub fn run(input: Vec<String>) -> anyhow::Result<()> {
    let mut cost: u32 = part_one(&input);
    println!("PART 1: {cost}");

    cost = part_two(&input);
    println!("PART 2: {cost}");

    Ok(())
}

