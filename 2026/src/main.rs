use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = env::args().nth(1).expect("usage: cargo run -- <day>");
    let input = fs::read_to_string(format!("inputs/day{day}/real.txt"))?;

    match day.as_str() {
        "01" => {
            println!("Part 1: {}", aoc2026::day01::part1(&input));
            // println!("Part 2: {}", aoc_2026::day01::part2(&input));
        }
        _ => eprintln!("Unknown day: {day}"),
    }

    Ok(())
}
