use aoc2026::day06;
use std::fs;

#[test]
fn parse_to_adj_list() {
    let input = fs::read_to_string("inputs/day06/test.txt").unwrap();
    let (adj_list, max) = day06::parse_to_adj_list(&input);
    assert_eq!(max, 9);
    for (node, count) in [
        (1, 3),
        (2, 2),
        (3, 2),
        (4, 2),
        (5, 3),
        (6, 4),
        (7, 2),
        (8, 3),
        (9, 3),
    ] {
        assert_eq!(adj_list[node].len(), count);
    }
}

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day06/test.txt").unwrap();
    assert_eq!(day06::part1(&input), 6);
}

#[test]
fn part2() {
    let input = fs::read_to_string("inputs/day06/test.txt").unwrap();
}
