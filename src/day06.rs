#![cfg(feature = "day06")]

use std::fs::read_to_string;

use petgraph::{algo::dijkstra, graph::UnGraph};

type NodeType = u32;

#[derive(Debug)]
struct LightGraph {
    g: UnGraph<NodeType, ()>,
}

impl LightGraph {
    pub fn from_str(input: &str) -> Self {
        let edges: Vec<(NodeType, NodeType)> = input
            .trim()
            .lines()
            .flat_map(|l| {
                let mut parts = l.split('-');
                let node1 = parts.next().expect("Row must contain a start node");
                // iterate over the right side of "node1-node2,node3,n.."
                parts
                    .next()
                    .expect("Row must contain a right side")
                    .split(',')
                    .map(|node2| {
                        (
                            // Nodes in the challenge are 1-based, but petgraph expects 0-based.
                            // Subtract 1 on each node.
                            node1.parse::<NodeType>().unwrap() - 1,
                            node2.parse::<NodeType>().unwrap() - 1,
                        )
                    })
                    .collect::<Vec<(NodeType, NodeType)>>()
            })
            .collect();

        let mut g = UnGraph::<NodeType, ()>::from_edges(edges);
        // Set ids as node weights, compensate for 0-based index
        for (i, w) in g.node_weights_mut().enumerate() {
            *w = i as NodeType + 1;
        }
        LightGraph { g }
    }

    pub fn eccentricities(&self) -> Vec<(NodeType, usize)> {
        self.g
            .node_indices()
            .map(|s| {
                let dists = dijkstra(&self.g, s, None, |_| 1_usize);
                let max_value = dists.values().copied().max().unwrap_or(0);
                (self.g[s], max_value)
            })
            .filter(|(_, max_value)| *max_value > 0)
            .collect()
    }

    pub fn center(&self) -> u32 {
        self.eccentricities()
            .iter()
            .min_by_key(|(_idx, ecc)| ecc)
            .expect("Center must exist")
            .0
    }
}

pub fn day06(path: &str) {
    let data = read_to_string(path).expect("Could not read input file");
    println!("Day 06");

    println!(" part1: {}", part1(data.as_str()));
}

fn part1(input: &str) -> u64 {
    let lg = LightGraph::from_str(input);
    lg.center().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_light_graph() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);

        // This corresponds to the edge 3-1
        assert!(lg.g.contains_edge(2.into(), 0.into()));
    }

    #[test]
    fn test_eccentricities() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);
        let eccentricities = lg.eccentricities();

        let expected = vec![
            (1, 3),
            (2, 4),
            (3, 4),
            (4, 4),
            (5, 3),
            (6, 2),
            (7, 4),
            (8, 3),
            (9, 3),
        ];
        assert_eq!(eccentricities, expected);
    }

    #[test]
    fn test_center() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);

        assert_eq!(lg.center(), 6);
    }
}
