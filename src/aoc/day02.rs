const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part_one(commands: &str) -> usize {
    let mut res: usize = 0;

    let mut waypoints = WAYPOINTS.iter().copied().cycle();
    waypoints.next();

    for c in commands.chars() {
        res += waypoints.position(|w| w == c).unwrap() + 1;
    }

    res
}

fn part_two(commands: &str) -> usize {
    let mut res: usize = 0;

    let mut waypoints: Vec<&char> = WAYPOINTS[1..].iter().rev().collect();
    waypoints.insert(0, &WAYPOINTS[0]);

    let mut gap: usize = 5;
    for (i, w) in waypoints.iter().enumerate() {
        let mut count: usize = commands.chars().filter(|c| c == *w).collect::<Vec<char>>().len();
        if count == 0 {
            gap -= 1;
        }

        if i > 0 && count > 0 {
            count -= 1;
            res += gap;
            gap = 5;
        }

        res += count * 6;
    }

    res
}

pub fn run(input: String) -> anyhow::Result<()> {
    let commands = input.as_str();

    let mut steps = part_one(commands);
    println!("PART 1: {steps}");

    steps = part_two(commands);
    println!("PART 2: {steps}");

    Ok(())
}

