pub fn part1_matcher(input: &str) -> usize {
    let len = input.len();
    let bytes = input.as_bytes();
    for chunk_size in 1..len {
        let mut ref_chunk = bytes[0..chunk_size].to_vec();
        let maskable = bytes.chunks(chunk_size).skip(1).all(|chunk| {
            chunk.iter().zip(ref_chunk.iter_mut()).all(|(&l, r)| {
                if l == *r || l == b'?'{
                    return true;
                }
                if *r == b'?' {
                    *r = l;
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
