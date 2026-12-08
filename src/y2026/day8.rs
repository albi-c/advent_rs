use advent::prelude::*;

parse!((String, usize, usize), "Seed: " string(alpha+) "\nPassword start: " usize "\nPassword length: " usize);

fn get_step_index(offset: usize) -> usize {
    (((1 + 8 * offset).isqrt() - 1) / 2) + 1
}

fn get_char(seed: &[u8], pos: usize) -> u8 {
    if pos < seed.len() {
        return seed[pos];
    }

    let step = get_step_index(pos - seed.len());
    let step_start = seed.len() + (step * step - step) / 2;
    let step_offset = step - 1 - (pos - step_start);

    get_char(seed, step - 1 + step_offset)
}

fn solve(seed: &[u8], start: usize, length: usize) -> String {
    String::from_utf8((start-1..start-1+length)
        .map(|i| get_char(seed, i)).collect_vec()).unwrap()
}

pub fn part1(input: Input) -> impl Display {
    let (seed, start, length) = input;
    solve(seed.as_bytes(), start, length)
}

pub fn part2(input: Input) -> impl Display {
    let (seed, start, length) = input;
    solve(seed.as_bytes(), start + 100000000000000, length)
}
