use advent::prelude::*;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Color {
    None,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

parse!(Vec<Vec<Color>>, lines({
    '?' => Color::None,
    'r' => Color::Red,
    'o' => Color::Orange,
    'y' => Color::Yellow,
    'g' => Color::Green,
    'b' => Color::Blue,
    'v' => Color::Violet,
}+));

fn check_length(target: &[Color], len: usize) -> bool {
    assert!(len <= target.len());
    if len == target.len() {
        return true;
    }
    let mut seq = vec![Color::None; len];
    for (&a, i) in target.iter().zip((0..len).cycle()) {
        let b = &mut seq[i];
        if *b == Color::None {
            *b = a;
        } else if *b != a && a != Color::None {
            return false;
        }
    }
    true
}

pub fn part1(input: Input) -> impl Display {
    input.into_iter()
        .map(|target| (1..=target.len())
            .find(|&len| check_length(&target, len))
            .unwrap())
        .sum::<usize>()
}

pub fn part2(input: Input) -> impl Display {
    let input = input.join(&[] as &[Color]);
    (1..=input.len())
        .find(|&len| check_length(&input, len))
        .unwrap()
}
