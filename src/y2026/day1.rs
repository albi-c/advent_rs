use advent::prelude::*;

parse!(Vec<usize>, lines(usize));

fn solve(input: Input, most_common: bool) -> usize {
    input.iter()
        .copied()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, count)|
            if most_common { -(count as isize) } else { count as isize })
        .take(3)
        .map(|(value, _)| value)
        .product::<usize>()
}

pub fn part1(input: Input) -> impl Display {
    solve(input, true)
}

pub fn part2(input: Input) -> impl Display {
    solve(input, false)
}
