#![cfg(feature = "day06")]

use std::{collections::HashMap, fs::read_to_string};

use petgraph::{
    algo::dijkstra,
    graph::{NodeIndex, UnGraph},
};

type NodeType = u32;
type PositionMap = HashMap<NodeIndex, (i32, i32)>;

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

    pub fn position_of(&self, node_id: NodeType, first_three: &[(i32, i32)]) -> (i32, i32) {
        // Make sure we really get three starting nodes
        assert_eq!(first_three.len(), 3);
        // Remember the positions of the knownn nodes
        let positions = self.determine_positions();

        let transformed_positions = transform_positions(&positions, first_three);

        *transformed_positions
            .get(&NodeIndex::new((node_id - 1) as usize))
            .unwrap()
    }

    fn determine_positions(&self) -> PositionMap {
        let mut positions = HashMap::new();

        // find an arbitrary corner to start with
        let first_corner_node = self
            .g
            .node_indices()
            .filter(|&n| self.g.neighbors(n).count() == 2)
            .nth(2) // arbitrary
            .expect("Must have at least one corner node in the graph");

        // Fix the corner node at (0,0)
        positions.insert(first_corner_node, (0, 0));
        // Fix the neighbors of the first node at (1,0) and (0,1) respectively
        // That will fix the graph on the plane
        let first_neighbors: Vec<NodeIndex> = self.g.neighbors(first_corner_node).collect();
        positions.insert(first_neighbors[0], (1, 0));

        // Determine the side length of the grid
        let nr_side_nodes: i32 = self
            .g
            .node_indices()
            .filter(|&n| self.g.neighbors(n).count() < 4)
            .count()
            .try_into()
            .unwrap();
        // If the side length is n, then there are
        // 2*n + (n-2)*2 edge nodes = 2n + 2n - 4 = 4n - 4
        let grid_len: i32 = (nr_side_nodes + 4) / 4;

        // first row: the neighbor to the right is the one that has less neighbors on its own
        // Do not count already assigned nodes
        let mut previous_node = first_neighbors[0];
        for x in 2..grid_len {
            let current_node = self
                .g
                .neighbors(previous_node)
                .filter(|n| !positions.keys().any(|k| *k == *n))
                .min_by_key(|&n| self.g.neighbors(n).count())
                .unwrap();
            positions.insert(current_node, (x, 0));
            previous_node = current_node;
        }

        let mut down_node = first_neighbors[1];

        // Rest of the rows, start from the down node and move right from it
        // all but the last row
        'outer: for y in 1..grid_len {
            positions.insert(down_node, (0, y));
            previous_node = down_node;
            // determine next down node if any
            // In the last row the calculation will be wrong but it won't be used
            let Some(next_down) = self
                .g
                .neighbors(previous_node)
                .filter(|n| !positions.keys().any(|k| *k == *n))
                .min_by_key(|&n| self.g.neighbors(n).count())
            else {
                break 'outer;
            };
            down_node = next_down;

            for x in 1..grid_len {
                if let Some(current_node) = self
                    .g
                    .neighbors(previous_node)
                    .filter(|n| !positions.keys().any(|k| *k == *n))
                    .max_by_key(|&n| {
                        self.g
                            .neighbors(n)
                            .filter(|nn| positions.keys().any(|&k| k == *nn))
                            .count()
                    })
                {
                    positions.insert(current_node, (x, y));
                    previous_node = current_node;
                }
            }
        }

        positions
    }
}

fn transform_positions(positions: &PositionMap, first_three: &[(i32, i32)]) -> PositionMap {
    // determine translation, rotation and possible flipping

    let source: Vec<(i32, i32)> = (0..3)
        .map(|i| {
            *positions
                .get(&NodeIndex::new(i))
                .expect("The first three nodes must have known positions")
        })
        .collect();

    let transforms: [fn((i32, i32)) -> (i32, i32); 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    for transform in transforms {
        let transformed_first = transform(source[0]);
        let translation = (
            first_three[0].0 - transformed_first.0,
            first_three[0].1 - transformed_first.1,
        );

        let apply = |(x, y): (i32, i32)| {
            let (x, y) = transform((x, y));
            (x + translation.0, y + translation.1)
        };

        if apply(source[1]) == first_three[1] && apply(source[2]) == first_three[2] {
            return positions
                .iter()
                .map(|(&node, &position)| (node, apply(position)))
                .collect();
        }
    }

    panic!("The first three points do not determine a valid grid transformation");
}

pub fn day06(path: &str) {
    let data = read_to_string(path).expect("Could not read input file");
    println!("Day 06");

    // println!(" part1: {}", part1(data.as_str()));
    println!(" part2: {:?}", part2(data.as_str()));
}

fn part1(input: &str) -> u64 {
    let lg = LightGraph::from_str(input);
    lg.center().into()
}

fn part2(input: &str) -> (i32, i32) {
    let lg = LightGraph::from_str(input);
    lg.position_of(2026, &[(47, 30), (29, 59), (56, 35)])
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

    #[test]
    fn test_position_of() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);
        let position_of_7 = lg.position_of(7, &[(11, 20), (10, 22), (12, 20)]);

        assert_eq!(position_of_7, (12, 22));
    }

    #[test]
    fn test_determine_positions() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);

        let positions = lg.determine_positions();

        assert_eq!(*positions.get(&NodeIndex::new(6)).unwrap(), (2, 2));
    }
}
