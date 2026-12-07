use aoc2026::day07;
use std::fs;

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day07/test.txt").unwrap();
    assert_eq!(day07::part1(&input), (10185,13797));
}

#[test]
fn part2() {
    // let input = fs::read_to_string("inputs/day00/test.txt").unwrap();
}
