use advent::prelude::*;

parse!(String, string(alpha+));

fn parse_color(ch: u8) -> i32 {
    match ch {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[extend_type(<T: Iterator<Item = i32>> for T)]
fn total_distance(self) -> i32 {
    self
        .fold((0, 0), |(steps, pos), target| {
            let distance = if pos == target {
                6
            } else if pos < target {
                target - pos
            } else {
                6 - pos + target
            };
            (steps + distance, target)
        }).0
}

pub fn part1(input: Input) -> impl Display {
    input
        .bytes()
        .map(parse_color)
        .total_distance()
}

pub fn part2(input: Input) -> impl Display {
    input.
        bytes()
        .map(parse_color)
        .sorted_unstable_by_key(|&c| if c == 0 {
            0
        } else {
            6 - c
        })
        .total_distance()
}
