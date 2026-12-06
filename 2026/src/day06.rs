const MAX_INDEX: usize = 3000;

pub fn parse_to_adj_list(input: &str) -> ([Vec<usize>; MAX_INDEX], usize) {
    let mut adj_list: [Vec<usize>; MAX_INDEX] = std::array::from_fn(|_| Vec::with_capacity(4));
    let mut nodes = 0;
    for line in input.lines() {
        let dash_pos = line.chars().position(|c| c == '-').expect("dash present");
        let root_node = line[..dash_pos].parse::<usize>().expect("root is a number");
        let joining_nodes = line[dash_pos + 1..].split(",");
        nodes += usize::from(adj_list[root_node].is_empty());
        for joining_node in joining_nodes {
            let joining_node = joining_node
                .parse::<usize>()
                .expect("joining node is a number");
            nodes += usize::from(adj_list[joining_node].is_empty());
            adj_list[root_node].push(joining_node);
            adj_list[joining_node].push(root_node);
        }
    }
    (adj_list, nodes)
}

pub fn part1(input: &str) -> usize {
    let (adj_list, nodes) = parse_to_adj_list(input);
    let centre = nodes.isqrt() / 2;
    let first_corner = adj_list
        .iter()
        .position(|x| x.len() == 2)
        .expect("got corner");
    let mut grid = vec![vec![0; centre + 1]; centre + 1];
    grid[0][0] = first_corner;
    grid[0][1] = adj_list[first_corner][0];
    let mut prev = (first_corner, grid[0][1]);
    for cell in grid[0].iter_mut().skip(2) {
        let next = adj_list[prev.1]
            .iter()
            .find(|&&node| node != prev.0 && adj_list[node].len() == 3)
            .expect("has next node")
            .to_owned();
        *cell = next;
        prev = (prev.1, next);
    }
    grid[1][0] = adj_list[first_corner][1];
    let mut prev = (first_corner, grid[1][0]);
    for row in grid.iter_mut().skip(2) {
        let next = adj_list[prev.1]
            .iter()
            .find(|&&node| node != prev.0 && adj_list[node].len() == 3)
            .expect("has next node")
            .to_owned();
        row[0] = next;
        prev = (prev.1, next);
    }
    for r in 1..=centre {
        for c in 1..=centre {
            let top_left = grid[r - 1][c - 1];
            let candidates_top = &adj_list[grid[r - 1][c]];
            let candidates_left = &adj_list[grid[r][c - 1]];
            let x = candidates_top
                .iter()
                .filter(|&&x| x != top_left)
                .find(|x| candidates_left.contains(x))
                .expect("should have next")
                .to_owned();
            grid[r][c] = x;
        }
    }

    grid[centre][centre]
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
