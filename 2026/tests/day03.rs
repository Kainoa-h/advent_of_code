use aoc2026::day03;
use std::fs;

#[test]
fn part1() {
    let input = fs::read_to_string("inputs/day03/test.txt").unwrap();
    assert_eq!(day03::part1(&input), 30);
}

// #[test]
// fn part2() {
//     let input = fs::read_to_string("inputs/day03/test.txt").unwrap();
//     assert_eq!(day01::part2(&input), 193050);
// }
