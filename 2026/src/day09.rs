const BF: u8 = b'F';
const B7: u8 = b'7';
const BL: u8 = b'L';
const BJ: u8 = b'J';
const BI: u8 = b'|';
const BH: u8 = b'-';
const B_: u8 = b'.';

const T: Option<bool> = Some(true);
const F: Option<bool> = Some(false);

const BASE_PRINT_TIME: fn(u8) -> Option<usize> = |tile| {
    match tile {
        BI => Some(2),
        BH => Some(3),
        BF => Some(5),
        B7 => Some(7),
        BL => Some(11),
        BJ => Some(13),
        _ => None,
    }
};

pub fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

pub fn fill(grid: &mut [Vec<u8>]) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut has_changes = false;
    let get_connection = |cell: Option<u8>, connects: fn(u8) -> bool| -> Option<bool> {
        match cell {
            Some(B_) => None,
            Some(tile) => Some(connects(tile)),
            None => F,
        }
    };

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != B_ {
                continue;
            }
            let above = get_connection(r.checked_sub(1).map(|r| grid[r][c]), |tile: u8| {
                matches!(tile, B7 | BF | BI)
            });
            let left = get_connection(c.checked_sub(1).map(|c| grid[r][c]), |tile: u8| {
                matches!(tile, BH | BF | BL)
            });
            let right = get_connection(grid[r].get(c + 1).cloned(), |tile: u8| {
                matches!(tile, BH | BJ | B7)
            });
            let below = get_connection(grid.get(r + 1).map(|row| row[c]), |tile: u8| {
                matches!(tile, BI | BJ | BL)
            });

            grid[r][c] = match (above, left, right, below) {
                (_, F, F, F) | (F, _, F, F) | (F, F, _, F) | (F, F, F, _) => continue,
                (T, _, T, _) | (_, F, _, F) => BL,
                (T, T, _, _) | (_, _, F, F) => BJ,
                (_, T, _, T) | (F, _, F, _) => B7,
                (_, _, T, T) | (F, F, _, _) => BF,
                (T, _, _, T) | (_, F, F, _) => BI,
                (_, T, T, _) | (F, _, _, F) => BH,
                _ => continue,
            };
            has_changes = true;
        }
    }
    has_changes
}

pub fn calculate_print_time(grid: &[Vec<u8>]) -> usize {
    let mut time = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            time += BASE_PRINT_TIME(cell).map_or(0, |base| base * (1 + r + c * 1_000));
        }
    }
    time
}

pub fn part1(input: &str) -> usize {
    let mut grid = parse(input);
    while fill(&mut grid) {}
    calculate_print_time(&grid)
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
