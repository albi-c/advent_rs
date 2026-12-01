use advent::prelude::*;

parse!(Vec<usize>, lines(usize));

fn solve(input: Input, most_common: bool) -> usize {
    input.iter()
        .copied()
        .sorted_unstable()
        .dedup_with_count()
        .sorted_by_key(|&(count, _)|
            if most_common { -(count as isize) } else { count as isize })
        .take(3)
        .map(|(_, value)| value)
        .product::<usize>()
}

pub fn part1(input: Input) -> impl Display {
    solve(input, true)
}

pub fn part2(input: Input) -> impl Display {
    solve(input, false)
}
