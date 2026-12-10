use std::{
    fs::{self, File}, io::{ BufRead, BufReader }
};

pub fn read_file(day: u32) -> anyhow::Result<String> {
    let path: &str = &format!("./res/day{day:<02}");

    let file: String = fs::read_to_string(path)?;
    let file: String = file.trim().to_string();

    Ok(file)
}

pub fn read_lines(day: u32) -> anyhow::Result<Vec<String>> {
    let file_name: &str = &format!("./res/day{day:<02}");
    let file: File = File::open(file_name)?;

    let lines = BufReader::new(file).lines()
        .map_while(Result::ok)
        .map(|l| l.trim().to_string())
        .collect::<Vec<String>>();

    Ok(lines)
}

