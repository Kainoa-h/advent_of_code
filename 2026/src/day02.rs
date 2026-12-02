fn color_to_index(x: char) -> usize {
    match x {
        'r' => 0_usize,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color: {x:?}"),
    }
}

pub fn part1(input: &str) -> usize {
    let mut current_color_idx = 0;
    let mut steps = 0;
    for next_c in input.chars() {
        let next_color_idx = color_to_index(next_c);
        if next_color_idx > current_color_idx {
            steps += next_color_idx - current_color_idx;
        } else if next_color_idx == current_color_idx {
            steps += 6;
        } else {
            let in_front = 5 - current_color_idx;
            steps += in_front + next_color_idx + 1;
        }

        current_color_idx = next_color_idx;
    }
    steps
}

pub fn part2_rearranger(input: &str) -> String {
    let mut bucket = [0; 6];
    for c in input.chars() {
        bucket[color_to_index(c)] += 1;
    }
    let mut new_input = String::with_capacity(input.len());
    new_input.push_str(&"r".repeat(bucket[0]));
    for (i, c) in ["r", "o", "y", "g", "b", "v"].into_iter().enumerate().skip(1).rev() {
        new_input.push_str(&c.repeat(bucket[i]));
    }
    new_input
}

pub fn part2(input: &str) -> usize {
    let new_input = part2_rearranger(input);
    part1(&new_input)
}
