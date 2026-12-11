pub fn parser(input: &str) -> impl Iterator<Item = impl Fn(i64) -> i64> + '_ {
    input.lines().map(|line| {
        let mut tokens = line.split_whitespace().skip(2);
        let [lhs, op, rhs, raw_condition @ ..]: [Option<&str>; 7] =
            std::array::from_fn(|_| tokens.next());
        let condition = move |acc: i64| match raw_condition {
            [None, None, None, None] => true,
            [Some("if"), Some("acc"), Some("<"), Some(limit)] => {
                acc < limit.parse::<i64>().unwrap()
            }
            [Some("if"), Some("acc"), Some(">"), Some(limit)] => {
                acc > limit.parse::<i64>().unwrap()
            }
            _ => unreachable!("Invalid condition: {raw_condition:?}"),
        };

        move |acc: i64| {
            if !condition(acc) {
                return acc;
            }
            match (lhs, op, rhs) {
                (Some("acc"), Some("+"), Some(b)) | (Some(b), Some("+"), Some("acc")) => {
                    acc + b.parse::<i64>().unwrap()
                }
                (Some("acc"), Some("-"), Some(b)) => acc - b.parse::<i64>().unwrap(),
                (Some(b), Some("-"), Some("acc")) => b.parse::<i64>().unwrap() - acc,
                _ => unreachable!("Invalid operation: {line:?}"),
            }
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
