pub fn parser(input: &str) -> impl Iterator<Item = impl Fn(i64) -> i64> + '_ {
    input.lines().map(|line| {
        let mut li = line.split(" ").skip(2);
        let inst: [Option<&str>; 7] = std::array::from_fn(|_| li.next());
        let base = move |acc: i64| match inst {
            [Some("acc"), Some("+"), Some(b), _, _, _, _]
            | [Some(b), Some("+"), Some("acc"), _, _, _, _] => acc + b.parse::<i64>().unwrap(),
            [Some("acc"), Some("-"), Some(b), _, _, _, _] => acc - b.parse::<i64>().unwrap(),
            [Some(b), Some("-"), Some("acc"), _, _, _, _] => b.parse::<i64>().unwrap() - acc,
            _ => unreachable!("Invalid instruction: {inst:?}"),
        };
        move |acc: i64| match inst {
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
        }
    })
}

pub fn part1(input: &str) -> i64 {
    let instructions = parser(input);
    instructions.fold(2026, |acc, inst| inst(acc))
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
