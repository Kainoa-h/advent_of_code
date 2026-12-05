use std::collections::HashSet;

pub fn button_press(input: usize, button: &str) -> usize {
    let first_char = button.as_bytes()[1];
    let second_char = button.as_bytes()[2];
    if first_char == b'o' {
        format!("{:o}", input).parse().unwrap()
    } else if first_char == b'b' {
        input / 10
    } else if first_char == b'*' {
        input * (second_char - b'0') as usize
    } else if first_char == b'/' {
        input / (second_char - b'0') as usize
    } else if second_char == b'-' {
        // change
        let from = first_char;
        let to = button.as_bytes()[4];
        input
            .to_string()
            .bytes()
            .map(|c| if c == from { to } else { c })
            .fold(0, |acc, c| acc * 10 + (c - b'0') as usize)
    } else {
        input * 10 + (first_char - b'0') as usize
    }
}

pub fn part1(input: &str) -> usize {
    let btns = input.trim().split(" ").collect::<Vec<&str>>();
    let mut distinct = HashSet::new();
    let mut total = 0;
    let mut try_insert = |x: usize| {
        if distinct.insert(x) {
            total += x;
        }
    };
    for btn1 in &btns {
        let a = button_press(0, btn1);
        if a == 0 {
            continue;
        }
        try_insert(a);
        for btn2 in &btns {
            let b = button_press(a, btn2);
            try_insert(b);
            for btn3 in &btns {
                let c = button_press(b, btn3);
                try_insert(c)
            }
        }
    }
    total
}

pub fn part2(input: &str) -> u32 {
    unimplemented!("{}", input.len());
}
