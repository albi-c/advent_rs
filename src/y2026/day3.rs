use advent::prelude::*;

parse!();

fn check_grid<P: Grid2Pos>(grid: &Grid2<bool>, positions: impl IntoIterator<Item = P>) -> Option<bool> {
    positions
        .into_iter()
        .try_fold(true, |state, pos| {
            Some(if !state {
                false
            } else {
                *grid.get(pos)?
            })
        })
}

pub fn part1(input: Input) -> impl Display {
    let grid = Grid2::<bool>::new_str(input, |ch| ch == '#');
    grid.search(|&x| x).map(|(pos, _)| {
        let mut count = 0;
        for d in 1.. {
            let positions = [
                (pos.0 + d, pos.1),
                (pos.0, pos.1 + d),
                (pos.0 + d, pos.1 + d),
            ];
            if let Some(matched) = check_grid(&grid, positions) {
                if matched {
                    count += 1;
                }
            } else {
                break;
            }
        }
        count
    }).sum::<usize>()
}

pub fn part2(input: Input) -> impl Display {
    let grid = Grid2::<bool>::new_str(input, |ch| ch == '#');
    grid.search(|&x| x).map(|(pos, _)| {
        let pos = (pos.0 as isize, pos.1 as isize);
        let mut count = 0;
        for d in 1.. {
            let mut any_inside = false;
            for rot in 0..d {
                let offset = (d - rot, rot);
                let positions = [
                    (pos.0 + offset.0, pos.1 + offset.1),
                    (pos.0 + offset.0 - offset.1, pos.1 + offset.1 + offset.0),
                    (pos.0 - offset.1, pos.1 + offset.0),
                ];
                if let Some(matched) = check_grid(&grid, positions) {
                    if matched {
                        let mut check = [pos, positions[0], positions[1], positions[2]];
                        check.sort_unstable();
                        count += 1;
                    }
                    any_inside = true;
                }
            }
            if !any_inside {
                break;
            }
        }
        count
    }).sum::<usize>()
}
