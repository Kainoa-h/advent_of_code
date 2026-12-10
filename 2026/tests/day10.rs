use aoc2026::day10;
use std::fs;

#[test]
fn part1_small() {
    let input = fs::read_to_string("inputs/day10/test.txt").unwrap();
    let input = input.split("\n\n").next().unwrap();
    assert_eq!(day10::part1(input), 28);
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day10/test.txt").unwrap();
    assert_eq!(day10::part1(&input), 48384);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day10/test.txt").unwrap();
}
