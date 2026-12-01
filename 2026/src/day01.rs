pub fn part1(input: &str) -> u32 {
    let mut bucket = [0_u32; 1000];
    for line in input.lines() {
        let x = str::parse::<usize>(line).unwrap();
        bucket[x] += 1;
    }
    let (mut one, mut two, mut three) = (0, 0, 0);
    for (n, &count) in bucket.iter().enumerate() {
        if count > bucket[one] {
            three = two;
            two = one;
            one = n;
        } else if count > bucket[two] {
            three = two;
            two = n;
        } else if count > bucket[three] {
            three = n;
        }
    }

    (one * two * three) as u32
}

pub fn part2(input: &str) -> u32 {
    let mut bucket = [0_u32; 1000];
    for line in input.lines() {
        let x = str::parse::<usize>(line).unwrap();
        bucket[x] += 1;
    }
    let sentinel = bucket.iter().position(|&x| x != 0).unwrap();
    let (mut one, mut two, mut three) = (sentinel, sentinel, sentinel);
    for (n, &count) in bucket.iter().enumerate() {
        if count == 0 {
            continue;
        }
        if count < bucket[one] {
            three = two;
            two = one;
            one = n;
        } else if count < bucket[two] {
            three = two;
            two = n;
        } else if count < bucket[three] {
            three = n;
        }
    }

    (one * two * three) as u32
}
