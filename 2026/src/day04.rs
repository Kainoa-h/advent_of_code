pub fn part1_matcher(input: &str) -> usize {
    let len = input.len();
    let bytes = input.as_bytes();
    for chunk_size in 1..len {
        let maskable = (0..chunk_size).all(|offset| {
            let mut reference = bytes[offset];
            bytes[offset..].iter().step_by(chunk_size).skip(1).all(|&c| {
                if c == reference || c == b'?' {
                    return true;
                } else if reference == b'?' {
                    reference = c;
                    return true;
                }
                false
            })
        });
        if maskable {
            return chunk_size;
        }
    }
    len
}

pub fn part1(input: &str) -> usize {
    input.lines().map(part1_matcher).sum()
}

pub fn part2(input: &str) -> usize {
    let input = input.replace("\n", "");
    part1_matcher(&input)
}
