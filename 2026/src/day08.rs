use std::ops::Range;

pub fn parse_input(input: &str) -> (Vec<u8>, Range<usize>) {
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

    let start_idx = start - 1;
    let total_len = start_idx + len;
    let password_range = start_idx..start_idx + len;
    let mut password_buffer = Vec::with_capacity(total_len);
    seed.iter().for_each(|&b| password_buffer.push(b));
    (password_buffer, password_range)
}

pub fn part1(input: &str) -> String {
    let (mut buffer, pwd_range) = parse_input(input);
    let mut n = 1;
    while buffer.len() != pwd_range.end {
        let space_left = pwd_range.end - buffer.len();
        let copy_start = n - 1;
        let copy_end = copy_start + n;
        (copy_start..copy_end)
            .rev()
            .take(space_left)
            .for_each(|i| buffer.push(buffer[i]));
        n += 1;
    }

    unsafe { String::from_utf8_unchecked(buffer[pwd_range].to_vec()) }
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
