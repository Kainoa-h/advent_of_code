use aoc2026::day02;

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

#[test]
fn part2_rearranger() {
    let cases = [
        ("rybryb", "rrbbyy"),
        ("vrvbvg", "rvvvbg"),
        ("groovyyoyo", "rvgyyyoooo"),
    ];
    for case in cases {
        assert_eq!(day02::part2_rearranger(case.0), case.1);
    }
}

#[test]
fn part2() {
    let cases = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("vvvvvv", 35),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];
    for case in cases {
        assert_eq!(day02::part2(case.0), case.1);
    }
}
