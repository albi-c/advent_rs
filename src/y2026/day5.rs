use std::collections::HashSet;
use advent::prelude::*;

parse!(Vec<Op>, repeat_sep(('[' {
    x: u8 => Op::Append(x),
    '*' x: u8 => Op::Multiply(x),
    '/' x: u8 => Op::Divide(x),
    x: alnum "->" y: alnum => Op::Replace(x, y),
    "oct" => Op::Octal,
    "bksp" => Op::Divide(10),
} ']'), ' '));

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Op {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(char, char),
    Octal,
}

fn variations(ops: &[Op], k: usize) -> impl IntoIterator<Item = Vec<Op>> {
    ops
        .into_iter()
        .copied()
        .combinations_with_replacement(k)
        .flat_map(|comb| comb.into_iter().permutations(3))
}

fn apply(op: Op, num: usize) -> usize {
    match op {
        Op::Append(x) => num * 10 + x as usize,
        Op::Multiply(x) => num * x as usize,
        Op::Divide(x) => num / x as usize,
        Op::Replace(x, y) => usize::from_str(&num.to_string().replace(x, &y.to_string())).unwrap(),
        Op::Octal => usize::from_str(&format!("{num:o}")).unwrap(),
    }
}

fn calculate(ops: &[Op]) -> usize {
    ops.into_iter().fold(0, |acc, &op| apply(op, acc))
}

pub fn part1(input: Input) -> impl Display {
    let mut possible = HashSet::from([0]);
    for k in 1..=3 {
        for seq in variations(&input, k) {
            possible.insert(calculate(&seq));
        }
    }
    possible.into_iter().sum::<usize>()
}

pub fn part2(input: Input) -> impl Display {
    let mut seen = HashSet::from([0]);
    let mut queue = vec![0];
    while let Some(num) = queue.pop() {
        for &op in &input {
            let result = apply(op, num);
            if !matches!(result.checked_ilog10(), Some(4..)) && seen.insert(result) {
                queue.push(result);
            }
        }
    }
    seen.into_iter().sum::<usize>()
}
