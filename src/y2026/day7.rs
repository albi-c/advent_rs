use std::collections::HashMap;
use std::ops::{Add, Mul};
use advent::prelude::*;

parse!(Vec<(String, Position)>, lines(string(alpha+) " is " {
    "at " x: i64 ',' y: i64 => Position::At(x, y),
    x: i64 ',' y: i64 " from " id: string(alpha+) => Position::Offset(id, x, y),
    "between " a: string(alpha+) " and " b: string(alpha+) => Position::Between(a, b),
}));

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum Position {
    At(i64, i64),
    Offset(String, i64, i64),
    Between(String, String),
}

#[memoize(ctx, omit = input)]
fn resolve(ctx: _, input: &HashMap<String, Position>, id: String) -> (i64, i64) {
    match &input[&id] {
        Position::At(x, y) => (*x, *y),
        Position::Offset(id, dx, dy) => {
            let (x, y) = resolve(ctx, input, id.clone());
            (x + dx, y + dy)
        },
        Position::Between(a, b) => {
            let (ax, ay) = resolve(ctx, input, a.clone());
            let (bx, by) = resolve(ctx, input, b.clone());
            (ax.midpoint(bx), ay.midpoint(by))
        },
    }
}

pub fn part1(input: Input) -> impl Display {
    let input = input.into_iter().collect::<HashMap<_, _>>();
    let (x, y) = resolve(&mut Default::default(), &input, "SHOVEL".into());
    format!("{x},{y}")
}

fn get_variables(vars: &mut HashMap<String, [z3::ast::Real; 2]>, name: &str) -> [z3::ast::Real; 2] {
    vars.entry(name.into()).or_insert_with(|| [
        z3::ast::Real::fresh_const(&format!("{name}_x")),
        z3::ast::Real::fresh_const(&format!("{name}_y")),
    ]).clone()
}

pub fn part2(input: Input) -> impl Display {
    let mut vars = HashMap::new();
    let solver = z3::Solver::new();

    for (id, pos) in input {
        let [x, y] = get_variables(&mut vars, &id);

        match pos {
            Position::At(px, py) => {
                solver.assert(x.eq(z3::ast::Real::from_rational(px, 1)));
                solver.assert(y.eq(z3::ast::Real::from_rational(py, 1)));
            },
            Position::Offset(base, dx, dy) => {
                let [bx, by] = get_variables(&mut vars, &base);
                solver.assert(x.eq(bx.add(z3::ast::Real::from_rational(dx, 1))));
                solver.assert(y.eq(by.add(z3::ast::Real::from_rational(dy, 1))));
            },
            Position::Between(a, b) => {
                let [ax, ay] = get_variables(&mut vars, &a);
                let [bx, by] = get_variables(&mut vars, &b);
                solver.assert(x.mul(z3::ast::Real::from_rational(2, 1)).eq(ax.add(bx)));
                solver.assert(y.mul(z3::ast::Real::from_rational(2, 1)).eq(ay.add(by)));
            },
        }
    }

    for [x, y] in solver.solutions(&vars["X"], true).take(4) {
        return format!("{:?},{:?}", x.approx_f64().round() as i64, y.approx_f64().round() as i64);
    }
    unreachable!()
}
