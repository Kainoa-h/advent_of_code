use std::collections::HashMap;

#[derive(Clone)]
pub enum Node<'a> {
    TrueNode { x: usize, y: usize },
    MiddleNode { dep1: &'a str, dep2: &'a str },
    OffsetNode { dep: &'a str, dx: isize, dy: isize },
}

pub fn parse_input<'a>(input: &'a str) -> HashMap<&'a str, Node<'a>> {
    let mut map = HashMap::new();
    for line in input.trim().lines() {
        let split = line.split([',', ' ']).collect::<Vec<_>>();
        let node_name = split[0];
        if split[2] == "at" {
            let x = split[3].parse::<usize>().unwrap();
            let y = split[4].parse::<usize>().unwrap();
            map.insert(node_name, Node::TrueNode { x, y });
        } else if split[4] == "from" {
            let dx = split[2].parse::<isize>().unwrap();
            let dy = split[3].parse::<isize>().unwrap();
            let dep = split[5];
            map.insert(node_name, Node::OffsetNode { dep, dx, dy });
        } else {
            let dep1 = split[3];
            let dep2 = split[5];
            map.insert(node_name, Node::MiddleNode { dep1, dep2 });
        }
    }
    map
}

pub fn dependency_crawl<'a>(map: &mut HashMap<&'a str, Node<'a>>, target: &'a str) -> (usize, usize) {
    let target_node = map.get(&target).unwrap().clone();
    match target_node {
        Node::TrueNode { x, y } => (x, y),
        Node::MiddleNode { dep1, dep2 } => {
            let d1 = dependency_crawl(map, dep1);
            let d2 = dependency_crawl(map, dep2);
            let coords = ((d1.0 + d2.0) / 2, (d1.1 + d2.1) / 2);
            map.insert(
                target,
                Node::TrueNode {
                    x: coords.0,
                    y: coords.1,
                },
            );
            coords
        }
        Node::OffsetNode { dep, dx, dy } => {
            let d = dependency_crawl(map, dep);
            let coords = (d.0.saturating_add_signed(dx), d.1.saturating_add_signed(dy));
            map.insert(
                target,
                Node::TrueNode {
                    x: coords.0,
                    y: coords.1,
                },
            );
            coords
        }
    }
}

pub fn part1(input: &str) -> (usize, usize) {
    let mut map = parse_input(input);
    dependency_crawl(&mut map, "SHOVEL")
}

pub fn part2(input: &str) -> (usize, usize) {
    unimplemented!("{}", input.len());
}
