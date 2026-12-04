use aoc2026::day04;
use std::fs;

#[test]
fn part1_mini() {
    for (input, expected) in [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        assert_eq!(day04::part1_matcher(input), expected);
    }
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day04/test.txt").unwrap();
    assert_eq!(day04::part1(&input), 16);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day04/test2.txt").unwrap();
    assert_eq!(day04::part2(&input), 16);
}
