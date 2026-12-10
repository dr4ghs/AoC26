use crate::inputs;

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;

pub fn day_01() -> anyhow::Result<()> {
    let input = inputs::read_lines(1)?;

    println!(".*. DAY 1 .*.");
    day01::run(input)
}

pub fn day_02() -> anyhow::Result<()> {
    let input = inputs::read_file(2)?;
    
    println!(".*. DAY 2 .*.");
    day02::run(input)
}

pub fn day_03() -> anyhow::Result<()> {
    let input = inputs::read_lines(3)?;
    
    println!(".*. DAY 3 .*.");
    day03::run(input)
}

pub fn day_04() -> anyhow::Result<()> {
    let input = inputs::read_lines(4)?;
    
    println!(".*. DAY 4 .*.");
    day04::run(input)
}

pub fn day_05() -> anyhow::Result<()> {
    let input = inputs::read_file(5)?;
    
    println!(".*. DAY 5 .*.");
    day05::run(input)
}

pub fn day_06() -> anyhow::Result<()> {
    let input = inputs::read_lines(6)?;
    
    println!(".*. DAY 6 .*.");
    day06::run(input)
}

pub fn day_07() -> anyhow::Result<()> {
    let input = inputs::read_lines(7)?;
    
    println!(".*. DAY 7 .*.");
    day07::run(input)
}

pub fn all() -> anyhow::Result<()> {
    day_01()?;
    day_02()?;
    day_03()?;
    day_04()?;
    day_05()?;
    day_06()?;
    day_07()?;

    Ok(())
}

