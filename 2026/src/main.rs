use std::{env, fs};

macro_rules! run_days {
    ($day:expr, $input:expr; $($number:literal => $module:ident),+ $(,)?) => {{
        let input = $input;
        match $day {
            $(
                $number => {
                    println!("Part 1: {:?}", aoc2026::$module::part1(input));
                    println!("Part 2: {:?}", aoc2026::$module::part2(input));
                }
            )+
            day => eprintln!("Unknown day: {day}"),
        }
    }};
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = env::args().nth(1).expect("usage: cargo run -- <day>");
    let input = fs::read_to_string(format!("inputs/day{day}/real.txt"))?;
    let input = input.trim();

    run_days!(day.as_str(), input;
        "01" => day01,
        "02" => day02,
        "03" => day03,
        "04" => day04,
        "05" => day05,
        "06" => day06,
        "07" => day07,
        "08" => day08,
        "09" => day09,
        "10" => day10,
        "11" => day11,
    );

    Ok(())
}
