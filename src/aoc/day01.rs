use std::collections::HashMap;

fn part_one(ids: &[(u32, u32)]) -> u32 {
    ids.iter()
        .rev().take(3)
        .map(|t| t.1)
        .product::<u32>()
}

fn part_two(ids: &[(u32, u32)]) -> u32 {
    ids.iter()
        .take(3)
        .map(|t| t.1)
        .product::<u32>()
}

pub fn run(input: Vec<String>) -> anyhow::Result<()> {
    let mut ids: HashMap<u32, u32> = HashMap::new();
    input.iter()
        .flat_map(|id| id.parse::<u32>())
        .for_each(|id| {
            *ids.entry(id).or_insert(0) += 1;
        });

    let mut ids = ids.into_iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<_>>();
    ids.sort_unstable();

    let most = part_one(&ids);
    println!("PART 1: {most}");

    let least = part_two(&ids);
    println!("PART 2: {least}");

    Ok(())
}
