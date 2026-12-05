use aoc2026::day05;
use std::fs;

#[test]
fn button_tests() {
    for (current, button, expected) in [
        (0, "[3]", 3),
        (123, "[*2]", 246),
        (118, "[/7]", 16),
        (101, "[1->8]", 808),
        (173, "[oct]", 255),
        (26, "[bksp]", 2),
    ] {
        assert_eq!(
            day05::button_press(current, button),
            expected,
            "{}: {}",
            current,
            button
        );
    }
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day05/test.txt").unwrap();
    assert_eq!(day05::part1(&input), 4268);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day05/test.txt").unwrap();
    assert_eq!(day05::part2(&input), 35332647);
}
