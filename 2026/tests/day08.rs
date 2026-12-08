use aoc2026::day08;
use std::fs;

#[test]
fn parse_input() {
    let input = fs::read_to_string("inputs/day08/test.txt").unwrap();
    let (buffer, pwd_start_idx) = day08::parse_input(&input);
    assert_eq!(buffer.capacity(), 67);
    assert_eq!(buffer, Vec::from(b"abcde"));
    assert_eq!(pwd_start_idx, 59);
}

#[test]
fn part1_small() {
    let input = fs::read_to_string("inputs/day08/test2.txt").unwrap();
    assert_eq!(day08::part1(&input), "ac");
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day08/test.txt").unwrap();
    assert_eq!(day08::part1(&input), "dceacbed");
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day08/test.txt").unwrap();
}
