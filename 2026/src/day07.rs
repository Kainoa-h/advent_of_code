use std::collections::HashMap;

#[derive(Clone, Copy)]
pub enum Node<'a> {
    TrueNode { x: usize, y: usize },
    MiddleNode { dep1: &'a str, dep2: &'a str },
    OffsetNode { dep: &'a str, dx: isize, dy: isize },
}

pub fn parse_input<'a>(input: &'a str) -> HashMap<&'a str, Node<'a>> {
    let mut map = HashMap::new();
    for line in input.trim().lines() {
        let mut tokens = line.split([',', ' ']);
        let fields: [_; 6] = std::array::from_fn(|_| tokens.next());
        let (name, node) = match fields {
            [Some(name), _, Some("at"), Some(x), Some(y), _] => (
                name,
                Node::TrueNode {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            ),
            [Some(name), _, Some(dx), Some(dy), Some("from"), Some(dep)] => (
                name,
                Node::OffsetNode {
                    dep,
                    dx: dx.parse().unwrap(),
                    dy: dy.parse().unwrap(),
                },
            ),
            [Some(name), _, Some("between"), Some(dep1), _, Some(dep2)] => {
                (name, Node::MiddleNode { dep1, dep2 })
            }
            _ => unreachable!(),
        };
        map.insert(name, node);
    }
    map
}

pub fn dependency_crawl<'a>(
    map: &mut HashMap<&'a str, Node<'a>>,
    target: &'a str,
) -> (usize, usize) {
    let target_node = map[target];
    let coords = match target_node {
        Node::TrueNode { x, y } => return (x, y),
        Node::MiddleNode { dep1, dep2 } => {
            let d1 = dependency_crawl(map, dep1);
            let d2 = dependency_crawl(map, dep2);
            (d1.0.midpoint(d2.0), d1.1.midpoint(d2.1))
        }
        Node::OffsetNode { dep, dx, dy } => {
            let d = dependency_crawl(map, dep);
            (d.0.saturating_add_signed(dx), d.1.saturating_add_signed(dy))
        }
    };
    map.insert(
        target,
        Node::TrueNode {
            x: coords.0,
            y: coords.1,
        },
    );
    coords
}

pub fn part1(input: &str) -> (usize, usize) {
    let mut map = parse_input(input);
    dependency_crawl(&mut map, "SHOVEL")
}

pub fn parse_input2<'a>(input: &'a str) -> HashMap<&'a str, Node<'a>> {
    let mut map = HashMap::new();
    fn insert<'a>(map: &mut HashMap<&'a str, Node<'a>>, name: &'a str, new: Node<'a>) {
        if let Some(old) = map.get(name) {
            match (old, new) {
                (Node::MiddleNode { dep1: _a, dep2: _b }, Node::TrueNode { x: _c, y: _d }) => {
                    map.insert(name, new);
                }
                (
                    Node::MiddleNode { dep1: _a, dep2: _b },
                    Node::OffsetNode {
                        dep: _c,
                        dx: _d,
                        dy: _e,
                    },
                ) => {
                    map.insert(name, new);
                }
                (
                    Node::OffsetNode {
                        dep: _a,
                        dx: _b,
                        dy: _c,
                    },
                    Node::TrueNode { x: _d, y: _e },
                ) => {
                    map.insert(name, new);
                }
                _ => {}
            }
        } else {
            map.insert(name, new);
        }
    }

    for line in input.trim().lines() {
        let mut tokens = line.split([',', ' ']);
        let fields: [_; 6] = std::array::from_fn(|_| tokens.next());
        match fields {
            [Some(name), _, Some("at"), Some(x), Some(y), _] => {
                let node = Node::TrueNode {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                };
                insert(&mut map, name, node);
            }
            [Some(name), _, Some(dx), Some(dy), Some("from"), Some(dep)] => {
                let node = Node::OffsetNode {
                    dep,
                    dx: dx.parse().unwrap(),
                    dy: dy.parse().unwrap(),
                };
                let node2 = Node::OffsetNode {
                    dep: name,
                    dx: -(dx.parse::<isize>().unwrap()),
                    dy: -(dy.parse::<isize>().unwrap()),
                };
                insert(&mut map, name, node);
                insert(&mut map, dep, node2);
            }
            [Some(name), _, Some("between"), Some(dep1), _, Some(dep2)] => {
                let node = Node::MiddleNode { dep1, dep2 };
                insert(&mut map, name, node);
            }
            _ => unreachable!(),
        };
    }
    map
}

pub fn part2(input: &str) -> (usize, usize) {
    let mut map = parse_input2(input);
    dependency_crawl(&mut map, "X")
}
