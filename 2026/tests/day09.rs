use aoc2026::day09;
use std::fs;

fn visualise_grid(grid: &[Vec<u8>]) -> String {
    format!("\n{}", String::from_utf8(grid.join(&b'\n')).unwrap())
}

#[test]
fn filler() {
    let input = fs::read_to_string("inputs/day09/test.txt").unwrap();
    let solution = fs::read_to_string("inputs/day09/test_sol.txt").unwrap();
    let solution_grid = day09::parse(&solution);

    let mut input_grid = day09::parse(&input);
    while day09::fill(&mut input_grid) {}
    assert_eq!(visualise_grid(&input_grid), visualise_grid(&solution_grid));
}

#[test]
fn calculate_print_time() {
    let solution = fs::read_to_string("inputs/day09/test_sol.txt").unwrap();
    let solution_grid = day09::parse(&solution);
    assert_eq!( day09::calculate_print_time(&solution_grid), 290521);
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day09/test.txt").unwrap();
    assert_eq!(day09::part1(&input), 290521);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day09/test.txt").unwrap();
}
