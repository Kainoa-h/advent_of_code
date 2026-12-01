use aoc2026::day01;
use std::fs;

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day01/test.txt").unwrap();
    assert_eq!(day01::part1(&input), 186276);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day01/test.txt").unwrap();
    assert_eq!(day01::part2(&input), 193050);
}
