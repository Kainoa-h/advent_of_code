const BF: u8 = b'F';
const B7: u8 = b'7';
const BL: u8 = b'L';
const BJ: u8 = b'J';
const BI: u8 = b'|';
const BH: u8 = b'-';
const B_: u8 = b'.';

pub fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

pub fn fill(grid: &mut [Vec<u8>]) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut has_changes = false;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != B_ {
                continue;
            }
            let above = r.checked_sub(1).map_or(Some(false), |r| match grid[r][c] {
                B7 | BF | BI => Some(true),
                B_ => None,
                _ => Some(false),
            });
            let left = c.checked_sub(1).map_or(Some(false), |c| match grid[r][c] {
                BH | BF | BL => Some(true),
                B_ => None,
                _ => Some(false),
            });
            let right = grid[r].get(c + 1).map_or(Some(false), |&cell| match cell {
                BH | BJ | B7 => Some(true),
                B_ => None,
                _ => Some(false),
            });
            let bellow = grid.get(r + 1).map_or(Some(false), |row| match row[c] {
                BI | BJ | BL => Some(true),
                B_ => None,
                _ => Some(false),
            });
            let mut set = |trace: u8| {
                grid[r][c] = trace;
                has_changes = true;
            };
            match (above, left, right, bellow) {
                (Some(false), Some(false), Some(false), Some(false))
                | (_, Some(false), Some(false), Some(false))
                | (Some(false), _, Some(false), Some(false))
                | (Some(false), Some(false), _, Some(false))
                | (Some(false), Some(false), Some(false), _) => {}
                (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => set(BL),
                (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => set(BJ),
                (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => set(B7),
                (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => set(BF),
                (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => set(BI),
                (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => set(BH),
                _ => {}
            }
        }
    }
    has_changes
}

pub fn base_print_time(tile: u8) -> Option<usize> {
    match tile {
        BI => Some(2),
        BH => Some(3),
        BF => Some(5),
        B7 => Some(7),
        BL => Some(11),
        BJ => Some(13),
        _ => None,
    }
}

pub fn calculate_print_time(grid: &[Vec<u8>]) -> usize {
    let mut time = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            time += base_print_time(cell).map_or(0, |base| base * (1 + r + c * 1_000));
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
