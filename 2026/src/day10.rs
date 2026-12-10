use std::collections::{HashSet, VecDeque};

const WALL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

type Grid = Vec<Vec<u8>>;
type Point = (usize, usize);

pub struct IceMap {
    grid: Grid,
    robots: Vec<Point>,
}

impl IceMap {
    fn new(grid: Grid) -> Self {
        let robots = grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(c, &cell)| (cell == ROBOT).then_some((r, c)))
            })
            .collect::<Vec<Point>>();
        Self { grid, robots }
    }
}

pub fn parse_input(input: &str) -> Vec<IceMap> {
    let mut ice_maps = Vec::new();
    for maps in input.split("\n\n") {
        let mut grid = Vec::new();
        maps.lines().for_each(|x| grid.push(x.as_bytes().to_vec()));
        ice_maps.push(IceMap::new(grid));
    }
    ice_maps
}

pub fn count_steps_to_shelter(grid: &Grid, robot: Point) -> u64 {
    const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
    let mut visited = HashSet::from([robot]);
    let mut queue = VecDeque::<(Point, u64)>::from([(robot, 0)]);
    while let Some((pos, steps)) = queue.pop_front() {
        let steps = steps + 1;
        for dir in DIRECTIONS {
            if let (Some(r), Some(c)) = (
                pos.0.checked_add_signed(dir.0),
                pos.1.checked_add_signed(dir.1),
            ) {
                let next_point = (r, c);
                match grid[r][c] {
                    SHELTER => return steps,
                    WALL => continue,
                    _ => {}
                }
                if visited.insert(next_point) {
                    queue.push_back((next_point, steps));
                }
            }
        }
    }
    unreachable!()
}

pub fn compute_instructions(ice_map: &IceMap) -> u64 {
    ice_map
        .robots
        .iter()
        .map(|&r| count_steps_to_shelter(&ice_map.grid, r))
        .sum()
}

pub fn part1(input: &str) -> u64 {
    let ice_maps = parse_input(input);
    ice_maps.iter().map(compute_instructions).product()
}

pub fn part2(input: &str) -> u64 {
    unimplemented!("{}", input.len());
}
