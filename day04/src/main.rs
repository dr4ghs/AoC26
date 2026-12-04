use std::io::BufRead;

struct Pattern {
    data: String,
}

fn calculate_cost(code: String) -> Option<usize> {
    for len in 1..=code.len() {
        let pattern: String = code[..len].to_string();

        let mut start: usize = len;
        while start < code.len() {
            let mut end = start + len;
            if end > code.len() {
                end = code.len();
            }

            let window: String = code[start..end].to_string();

            let mut hit: bool = true;
            for n in 0..len {
                if window.chars().nth(n)? == '?' {
                    continue
                }

                if pattern.chars().nth(n)? != '?' && pattern.chars().nth(n)? != window.chars().nth(n)? {
                    hit = false;
                    break;
                }
            }

            if hit {
                start += len;

                if start >= code.len() {
                    return Some(len);
                }
            } else {
                break;
            }
        }
    }

    None
}

fn main() -> anyhow::Result<()> {
    let mut codes: Vec<String> = vec![];

    // ?rv
    // vrv rvrvrvrvr
    // ??c
    // cr

    // ogbvvb
    // ?

    for maybe_line in std::io::BufReader::new(std::fs::File::open("./res/input.txt")?).lines() {
        let line = maybe_line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        codes.push(line.to_string());
    }

    let mut cost: usize = 0;

    for c in codes {
        if let Some(val) = calculate_cost(c) {
            cost += val;
        }
    }

    println!("Cost: {cost}");

    Ok(())
}
