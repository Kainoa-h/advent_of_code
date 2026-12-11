pub fn parser(input: &str) -> Vec<impl Fn(i64) -> i64> {
    let mut instructions = Vec::new();
    for line in input.lines() {
        let mut li = line.split(" ").skip(2);
        let inst: [Option<&str>; 7] = std::array::from_fn(|_| li.next());
        let base = move |acc: i64| match inst {
            [Some("acc"), Some("+"), Some(b), _, _, _, _]
            | [Some(b), Some("+"), Some("acc"), _, _, _, _] => {
                acc + b.parse::<i64>().unwrap()
            }
            [Some("acc"), Some("-"), Some(b), _, _, _, _] => {
                acc - b.parse::<i64>().unwrap()
            }
            [Some(b), Some("-"), Some("acc"), _, _, _, _] => {
                b.parse::<i64>().unwrap() - acc
            }
            _ => unreachable!("Invalid instruction: {inst:?}"),
        };
        let wrap_condition = move |acc: i64| match inst {
            [
                Some(_),
                Some(_),
                Some(_),
                Some("if"),
                Some("acc"),
                Some(comp),
                Some(limit),
            ] => {
                let limit = limit.parse().unwrap();
                if comp == "<" && acc < limit || comp == ">" && acc > limit {
                    base(acc)
                } else {
                    acc
                }
            }
            [Some(_), Some(_), Some(_), None, None, None, None] => base(acc),
            _ => unreachable!("Invalid instruction: {inst:?}"),
        };
        instructions.push(wrap_condition);
    }
    instructions
}

pub fn part1(input: &str) -> i64 {
    let instructions = parser(input);
    let mut id = 2026;
    for inst in instructions {
        id = inst(id);
    }
    id
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
