use std::collections::{HashMap, HashSet};
use advent::graph::undirected_vec::UndirectedVecGraph;
use advent::prelude::*;

parse!(Vec<(usize, Vec<usize>)>, lines(usize '-' repeat_sep(usize, ',')));

fn to_graph(input: Input) -> UndirectedVecGraph<usize, ()> {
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
    graph
}

fn print_graph(graph: &UndirectedVecGraph<usize, ()>) {
    for (handle, value) in graph.iter() {
        print!("{value} ->");
        for ((conn, _), _) in graph.get_connections_ref(handle) {
            print!(" {conn}");
        }
        println!();
    }
}

pub fn part1(input: Input) -> impl Display {
    let graph = to_graph(input);
    let corners = graph.iter()
        .map(|(handle, _)| handle)
        .filter(|&handle| graph.get_connections(handle).map(|_| 1).sum::<usize>() == 2)
        .collect_vec();
    let corner_dists = corners.iter()
        .map(|&handle| graph
            .bfs(handle)
            .map(|(dist, handle)| (handle, dist))
            .collect::<HashMap<_, _>>())
        .collect_vec();
    for (handle, value) in graph.iter() {
        if corner_dists.iter().map(|dist| dist[&handle]).all_equal() {
            return *value;
        }
    }
    unreachable!()
}

pub fn part2(_input: Input) -> impl Display {
    0
}
