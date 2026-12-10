pub mod aoc;
pub mod inputs;

fn main() -> anyhow::Result<()> {
    aoc::all()?;

    Ok(())
}
