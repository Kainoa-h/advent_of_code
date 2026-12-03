pub fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

pub fn part1(input: &str) -> u32 {
    let map = parse(input);
    let mut squares = 0;
    for (r, row) in map.iter().enumerate().skip(1) {
        for (c, _) in row.iter().enumerate().skip(1).filter(|&x| *x.1) {
            let min_len = r.min(c);
            for i in 1..=min_len {
                squares += u32::from(map[r][c - i] && map[r - i][c] && map[r - i][c - i]);
            }
        }
    }

    squares
}

pub fn part2(input: &str) -> u32 {
    unimplemented!()
}
