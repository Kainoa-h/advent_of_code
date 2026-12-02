use aoc2026::day02;
use std::fs;

#[test]
fn part1() {
    let cases = [
        ("r", 6),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35)
    ];
    for case in cases {
        assert_eq!(day02::part1(case.0), case.1);
    }
}
