use std::collections::{HashMap, HashSet};
use advent::graph::Graph as _;
use advent::graph::undirected_vec::{UndirectedVecGraph, UndirectedVecGraphHandle};
use advent::prelude::*;

parse!(Vec<(usize, Vec<usize>)>, lines(usize '-' repeat_sep(usize, ',')));

type Handle = UndirectedVecGraphHandle;
type Graph = UndirectedVecGraph<usize, ()>;

fn to_graph(input: Input) -> (Graph, [Handle; 4]) {
    let mut graph = UndirectedVecGraph::new();
    let mut ids = HashSet::new();
    for (a, bs) in &input {
        ids.insert(*a);
        for b in bs {
            ids.insert(*b);
        }
    }
    let handles = ids.into_iter()
        .map(|id| (id, graph.insert(id))).collect::<HashMap<_, _>>();
    for (a, bs) in input {
        for b in bs {
            let a = handles[&a];
            let b = handles[&b];
            if graph.get_connection(a, b).is_none() {
                graph.connect(a, b, ());
            }
        }
    }
    (
        graph,
        [
            handles[&1],
            handles[&2],
            handles[&3],
            handles[&2026],
        ],
    )
}

fn graph_distance(graph: &Graph, handle: Handle) -> HashMap<Handle, usize> {
    graph
        .bfs(handle)
        .map(|(dist, handle)| (handle, dist))
        .collect()
}

fn graph_distances(graph: &Graph, handles: &[Handle]) -> Vec<HashMap<Handle, usize>> {
    handles.into_iter()
        .map(|&handle| graph_distance(graph, handle))
        .collect()
}

fn graph_corners(graph: &Graph) -> Vec<Handle> {
    graph.iter()
        .map(|(handle, _)| handle)
        .filter(|&handle| graph.get_connections(handle).map(|_| 1).sum::<usize>() == 2)
        .collect()
}

fn find_center(graph: &Graph) -> (Handle, usize) {
    let corners = graph_corners(&graph);
    let corner_dists = graph_distances(&graph, &corners);
    for (handle, value) in graph.iter() {
        if corner_dists.iter().map(|dist| dist[&handle]).all_equal() {
            return (handle, *value);
        }
    }
    unreachable!()
}

pub fn part1(input: Input) -> impl Display {
    let (graph, _) = to_graph(input);
    find_center(&graph).1
}

fn z3_dist(a: &z3::ast::Int, b: &z3::ast::Int) -> z3::ast::Int {
    a.lt(b).ite(&(b - a), &(a - b))
}

fn z3_distance_eq(x: &z3::ast::Int, y: &z3::ast::Int, px: &z3::ast::Int, py: &z3::ast::Int, dist: u32) -> z3::ast::Bool {
    (z3_dist(&x, &px) + z3_dist(&y, &py)).eq(dist)
}

fn fill_edge(grid: &mut Grid2<Option<Handle>>, graph: &Graph, start: Handle, end: Handle) {
    let end_dist = graph_distance(graph, end);
    let mut prev = start;
    let mut next = graph
        .neighbors(start)
        .find(|handle| end_dist[&handle] == end_dist[&start] - 1)
        .unwrap();
    while next != end {

    }
}

fn build_grid(graph: &Graph) -> Grid2<Handle> {
    let grid_size = graph.len().isqrt();
    assert_eq!(grid_size * grid_size, graph.len());

    let mut grid = Grid2::new_value((grid_size, grid_size), None);

    let corners = graph_corners(&graph);
    assert_eq!(corners.len(), 4);
    let corner_dist = graph_distance(&graph, corners[0]);

    grid[(0, 0)] = Some(corners[0]);
    let d1 = corner_dist[&corners[1]];
    let d2 = corner_dist[&corners[2]];
    let d3 = corner_dist[&corners[3]];
    let other_corners = if d1 == d2 {
        [corners[1], corners[2], corners[3]]
    } else if d2 == d3 {
        [corners[2], corners[3], corners[1]]
    } else {
        assert_eq!(d1, d3);
        [corners[1], corners[3], corners[2]]
    };
    grid[(0, grid_size - 1)] = Some(other_corners[0]);
    grid[(grid_size - 1, 0)] = Some(other_corners[1]);
    grid[(grid_size - 1, grid_size - 1)] = Some(other_corners[2]);

    fill_edge(&mut grid, graph, corners[0], other_corners[0]);
    fill_edge(&mut grid, graph, corners[0], other_corners[1]);
    fill_edge(&mut grid, graph, other_corners[0], other_corners[2]);
    fill_edge(&mut grid, graph, other_corners[1], other_corners[2]);

    grid.map(|x| x.unwrap_or(corners[0]))
    // grid.map(Option::unwrap)
}

pub fn part2(input: Input) -> impl Display {
    const ANCHOR_POSITIONS: [(u32, u32); 3] = [
        (47, 30),
        (29, 59),
        (56, 35),
    ];
    let (graph, anchors) = to_graph(input);
//     const ANCHOR_POSITIONS: [(u32, u32); 3] = [
//         (11, 20),
//         (10, 22),
//         (12, 20),
//     ];
//     let (graph, anchors) = to_graph(parse(r"7-8
// 6-9,8
// 1-4,6
// 5-7,6,2
// 9-2,4
// 3-1
// 8-3"));

    let grid_size = graph.len().isqrt();
    assert_eq!(grid_size * grid_size, graph.len());

    let [anchors @ .., target] = anchors;
    let target_dist = graph_distance(&graph, target);

    let anchor_dists = graph_distances(&graph, &anchors);

    let solver = z3::Solver::new();

    let x = z3::ast::Int::fresh_const("x");
    let y = z3::ast::Int::fresh_const("y");

    let positions = graph.iter().map(|(handle, _)| {
        let x = z3::ast::Int::fresh_const(&format!("x_{}", handle.to_index()));
        let y = z3::ast::Int::fresh_const(&format!("y_{}", handle.to_index()));
        (handle, (x, y))
    }).collect::<HashMap<_, _>>();

    for ((ax, ay), dist) in ANCHOR_POSITIONS.into_iter().zip(&anchor_dists) {
        solver.assert(z3_distance_eq(&x, &y, &ax.into(), &ay.into(), dist[&target] as u32));

        for (handle, (px, py)) in positions.iter() {
            solver.assert(z3_distance_eq(&x, &y, px, py, target_dist[handle] as u32));
            solver.assert(z3_distance_eq(px, py, &ax.into(), &ay.into(), dist[handle] as u32));
        }
    }
    let mut sol = "".to_string();
    for [x, y] in solver.solutions([x, y], true) {
        assert!(sol.is_empty());
        sol = format!("{x},{y}");
    }
    sol
}
