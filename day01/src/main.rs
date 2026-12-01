use std::collections::HashMap;
use std::io::BufRead;

use anyhow::Ok;

fn main() -> anyhow::Result<()> {
    let mut ids: HashMap<u32, u32> = HashMap::new();

    for maybe_line in std::io::BufReader::new(std::fs::File::open("./res/input.txt")?).lines() {
        let line = maybe_line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let id = line.parse::<u32>()?;
        *ids.entry(id).or_insert(0) += 1;
    }

    let mut ids = ids.into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<_>>();
    ids.sort_unstable();

    let most = ids.iter()
        .rev().take(3)
        .map(|t| t.1)
        .product::<u32>();

    let least = ids.iter()
        .take(3)
        .map(|t| t.1)
        .product::<u32>();

    println!("Most: {most}\nLeast: {least}");

    Ok(())
}
