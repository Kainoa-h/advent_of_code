use aoc2026::day11;
use std::fs;

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day11/test.txt").unwrap();
    assert_eq!(day11::part1(&input), 3545)
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day11/test.txt").unwrap();
}
