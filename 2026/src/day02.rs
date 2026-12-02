fn color_to_index(x: char) -> usize {
    match x {
        'r' => 1_usize,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid color: {x:?}"),
    }
}

pub fn part1(input: &str) -> usize {
    let _colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_color_idx = 1;
    let mut steps = 0;
    for next_c in input.chars() {
        let next_color_idx = color_to_index(next_c);
        if next_color_idx > current_color_idx {
            steps += next_color_idx - current_color_idx;
        } else if next_color_idx == current_color_idx {
            steps += 6;
        } else {
            let in_front = 6 - current_color_idx;
            steps += in_front + next_color_idx;
        }

        current_color_idx = next_color_idx;
    }
    steps
}

pub fn part2(input: &str) -> usize {
    part1(input)
}
