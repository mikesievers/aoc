#![cfg(feature = "day06")]

use std::{
    collections::{HashMap, VecDeque},
    fs::read_to_string,
};

use petgraph::{
    algo::{astar, dijkstra},
    graph::{NodeIndex, UnGraph},
};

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

    pub fn position_of(
        &self,
        node_id: NodeType,
        first_three: Vec<(NodeType, NodeType)>,
    ) -> (u32, u32) {
        // Make sure we really get three starting nodes
        assert_eq!(first_three.len(), 3);
        // Remember the positions of the knownn nodes
        let mut found: HashMap<NodeIndex, (u32, u32)> = HashMap::new();
        found.insert(NodeIndex::new(0), first_three[0]);
        found.insert(NodeIndex::new(1), first_three[1]);
        found.insert(NodeIndex::new(2), first_three[2]);

        // A workqueue for the nodes to process
        // The first 3 nodes are known and placed, keep processing until all neighbors are found
        // let mut workq: VecDeque<NodeType> = VecDeque::new();
        let mut workq: VecDeque<NodeIndex> = VecDeque::from(vec![
            NodeIndex::new(0),
            NodeIndex::new(1),
            NodeIndex::new(2),
        ]);

        println!("Finding node {node_id:?}");
        while let Some(v) = workq.pop_front() {
            println!("Inspecting {v:?}");
            let v_pos = *found.get(&v).expect("Known node must have a position");
            let neighbors = self.g.neighbors(v);
            for n in self.g.neighbors(v) {
                println!(" Neighbor: {n:?}");
            }
            for n in neighbors {
                println!(" Process neighbor {n:?}");
                let mut candidates = find_candidates(&found, v_pos);
                // println!("candidates: {candidates:?}");

                // for all candidates, check whether the neighbor has a manhatten distance to the
                // known locations that is smaller or equal to the graph distance
                // Do that for all candidate locations
                let matching_candidates = candidates
                    .iter()
                    .filter_map(|&c| {
                        let mut candidate = None;
                        let mut nr_found = 0;
                        for known_node in found.keys() {
                            // find distance from candidate for a known nodes
                            let (cost, _) =
                                astar(&self.g, *known_node, |finish| finish == n, |_| 1, |_| 0)
                                    .unwrap();
                            // If the manhatten distance is <= the path distance, count as a candidate -
                            // if more than one candidate is found, don't count any
                            let known_pos = found.get(known_node).unwrap();
                            println!(
                                " node {n:?}, cand {c:?}, manhattan {:?} cost {cost:?}",
                                manhattan(c, *known_pos),
                            );
                            if manhattan(c, *known_pos) <= cost {
                                nr_found += 1;
                                if nr_found == 1 {
                                    candidate = Some(c);
                                } else {
                                    candidate = None;
                                }
                            }
                        }
                        println!("Nr found {nr_found} at {candidate:?}");
                        candidate
                    })
                    .collect::<Vec<_>>();
                // if only exactly one location results,
                // assign it to that neighbor
                println!("Matching candidates: {matching_candidates:?}");
                if matching_candidates.len() == 1 {
                    let new_known_pos = matching_candidates[0];
                    // Then consider the neighbor done
                    found.insert(n, new_known_pos);
                    println!("Found {n:?} at {new_known_pos:?}");
                }
            }
            // If not all neighbors are found in the identified positions, push v back to the queue
            if !self.g.neighbors(v).all(|n| found.keys().any(|&v| n == v)) {
                // workq.push_back(v);
            }
            println!(" End of round: {found:?}");
            // panic!();
        }

        (42, 42)
    }
}

fn manhattan(a: (u32, u32), b: (u32, u32)) -> i32 {
    (a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs()
}

fn find_candidates(found: &HashMap<NodeIndex, (u32, u32)>, (x, y): (u32, u32)) -> Vec<(u32, u32)> {
    // Find all neighboring locations that do not correspond to found positions
    let mut candidates = Vec::new();
    for (dx, dy) in [(-1_i32, 0_i32), (0, -1), (1, 0), (0, 1)] {
        let new_cand = ((x as i32 + dx) as u32, (y as i32 + dy) as u32);
        if !found.values().any(|&e| e == new_cand) {
            candidates.push(new_cand);
        }
    }

    candidates
}

pub fn day06(path: &str) {
    let data = read_to_string(path).expect("Could not read input file");
    println!("Day 06");

    println!(" part1: {}", part1(data.as_str()));
    println!(" part2: {:?}", part2(data.as_str()));
}

fn part1(input: &str) -> u64 {
    let lg = LightGraph::from_str(input);
    lg.center().into()
}

fn part2(input: &str) -> (u32, u32) {
    let lg = LightGraph::from_str(input);
    lg.position_of(2026, vec![(47, 30), (29, 59), (56, 35)])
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
        let position_of_7 = lg.position_of(7, vec![(11, 20), (10, 22), (12, 20)]);

        assert_eq!(position_of_7, (12, 22));
    }
}
