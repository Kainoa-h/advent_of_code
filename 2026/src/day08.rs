pub fn parse_input(input: &str) -> (Vec<u8>, usize) {
    let mut lines_iter = input.lines();
    let mut get_field = |prefix: &str| -> &str {
        lines_iter
            .next()
            .and_then(|line| line.strip_prefix(prefix))
            .expect("Missing prefix")
            .trim()
    };
    let seed = get_field("Seed:").as_bytes();
    let start = get_field("Password start:")
        .parse::<usize>()
        .expect("invalid start");
    let len = get_field("Password length:")
        .parse::<usize>()
        .expect("invalid len");

    let total_len = start + len - 1;
    let mut password_buffer = Vec::with_capacity(total_len);
    seed.iter().for_each(|&b| password_buffer.push(b));
    (password_buffer, start - 1)
}

pub fn part1(input: &str) -> String {
    let (mut buffer, pwd_start_idx) = parse_input(input);
    let final_len = buffer.capacity();
    let mut n = 1;
    while buffer.len() != final_len {
        let chars_to_copy = (final_len - buffer.len()).min(n);
        (n - 1..n - 1 + n)
            .rev()
            .take(chars_to_copy)
            .for_each(|i| buffer.push(buffer[i]));
        n += 1;
    }

    unsafe { String::from_utf8_unchecked(buffer[pwd_start_idx..].to_vec()) }
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
