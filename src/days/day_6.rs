use std::{fs, time::Instant};

use itertools::Itertools;
use petgraph::{
    Graph,
    graph::{NodeIndex, UnGraph},
};

use crate::{Answer, answer};

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_6.txt").unwrap();
    let time_no_io = Instant::now();

    let mut edges: Vec<(u32, u32)> = vec![];

    file.lines().for_each(|line| {
        let mut split = line.split('-');
        let node = split
            .next()
            .expect("left half")
            .parse::<u32>()
            .expect("numbered node");

        split.next().expect("right half").split(',').for_each(|v| {
            edges.push((node, v.parse::<u32>().expect("numbered connected node")));
        });
    });

    println!("{:?}", edges);

    let graph = UnGraph::<i32, ()>::from_edges(edges);

    let corners = graph
        .node_indices()
        .filter(|&node| graph.edges(node).try_len().unwrap_or(0) == 2)
        .collect::<Vec<NodeIndex>>();

    corners
        .iter()
        .combinations(2)
        .for_each(|v| println!("{v:?}"));

    let mut part_1: u32 = 0;
    let mut part_2: u32 = 0;

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    answer!(part_1, part_2, duration, no_io_duration)
}

#[cfg(test)]
mod tests {}
