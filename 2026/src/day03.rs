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

fn diag_bottom_right_trees_iter(
    map: &[Vec<bool>],
    row_idx: usize,
    col_idx: usize,
) -> impl Iterator<Item = (usize, usize)> + '_ {
    map.iter()
        .enumerate()
        .skip(row_idx + 1)
        .flat_map(move |(r, row)| {
            row.iter()
                .enumerate()
                .skip(col_idx + 1)
                .filter(|&(_, &is_tree)| is_tree)
                .map(move |(c, _)| (r, c))
        })
}

pub fn part2(input: &str) -> u32 {
    let map = parse(input);
    let mut squares = 0;
    for (r, row) in map.iter().enumerate() {
        for (c, _) in row.iter().enumerate().filter(|&x| *x.1) {
            for (nr, nc) in diag_bottom_right_trees_iter(&map, r, c) {
                let (dr, dc) = (nr - r, nc - c);
                let a = map
                    .get(r + dc)
                    .and_then(|x| x.get(c.wrapping_sub(dr)))
                    .copied()
                    .unwrap_or_default();
                let b = map
                    .get(r + dc + dr)
                    .and_then(|x| x.get((c + dc).wrapping_sub(dr)))
                    .copied()
                    .unwrap_or_default();
                squares += u32::from(a && b);
            }
        }
    }
    drop(map);

    squares += part1(input);

    squares
}
