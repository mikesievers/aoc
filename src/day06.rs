#![cfg(feature = "day06")]

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs::read_to_string,
};

use petgraph::{
    algo::dijkstra,
    graph::{NodeIndex, UnGraph},
};

type NodeType = u32;
type PositionMap = HashMap<NodeIndex, (i32, i32)>;

#[derive(Debug)]
struct LightGraph {
    g: UnGraph<NodeType, ()>,
    node_by_id: HashMap<NodeType, NodeIndex>,
}

impl LightGraph {
    pub fn from_str(input: &str) -> Self {
        let edges: Vec<(NodeType, NodeType)> = input
            .trim()
            .lines()
            .flat_map(|l| {
                let mut parts = l.split('-');
                let node1 = parts.next().expect("Row must contain a start node");
                parts
                    .next()
                    .expect("Row must contain a right side")
                    .split(',')
                    .map(|node2| {
                        (
                            node1.parse::<NodeType>().unwrap(),
                            node2.parse::<NodeType>().unwrap(),
                        )
                    })
                    .collect::<Vec<(NodeType, NodeType)>>()
            })
            .collect();

        let ids: BTreeSet<NodeType> = edges
            .iter()
            .flat_map(|&(node1, node2)| [node1, node2])
            .collect();
        let mut g = UnGraph::<NodeType, ()>::default();
        let mut node_by_id = HashMap::new();
        for id in ids {
            let index = g.add_node(id);
            node_by_id.insert(id, index);
        }
        for (node1, node2) in edges {
            g.add_edge(node_by_id[&node1], node_by_id[&node2], ());
        }

        LightGraph { g, node_by_id }
    }

    fn node_index(&self, node_id: NodeType) -> NodeIndex {
        self.node_by_id
            .get(&node_id)
            .copied()
            .expect("Unknown node ID")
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
        assert_eq!(first_three.len(), 3);
        let node = self.node_index(node_id);
        let anchor_nodes = [1, 2, 3].map(|id| self.node_index(id));
        let positions = self.determine_positions();
        let transformed_positions = transform_positions(&positions, &anchor_nodes, first_three);

        *transformed_positions
            .get(&node)
            .expect("Node must have a known position")
    }

    fn determine_positions(&self) -> PositionMap {
        let corners: Vec<NodeIndex> = self
            .g
            .node_indices()
            .filter(|&node| self.g.neighbors(node).count() == 2)
            .collect();
        assert_eq!(corners.len(), 4, "Graph must be a dense rectangle");

        let first_corner = corners[2];
        let first_distances = dijkstra(&self.g, first_corner, None, |_| 1_usize);
        let opposite = corners
            .iter()
            .copied()
            .filter(|&node| node != first_corner)
            .max_by_key(|&node| first_distances[&node])
            .expect("Opposite corner must exist");
        let adjacent: Vec<NodeIndex> = corners
            .iter()
            .copied()
            .filter(|&node| node != first_corner && node != opposite)
            .collect();
        assert_eq!(adjacent.len(), 2, "Graph must be a dense rectangle");

        let x_corner = adjacent[0];
        let y_corner = adjacent[1];
        let x_distances = dijkstra(&self.g, x_corner, None, |_| 1_usize);
        let y_distances = dijkstra(&self.g, y_corner, None, |_| 1_usize);
        let width = first_distances[&x_corner];
        let height = first_distances[&y_corner];
        assert_eq!(
            self.g.node_count(),
            (width + 1) * (height + 1),
            "Graph must be a dense rectangle"
        );

        let width_i64 = i64::try_from(width).unwrap();
        let height_i64 = i64::try_from(height).unwrap();
        let positions: PositionMap = self
            .g
            .node_indices()
            .map(|node| {
                let first = i64::try_from(first_distances[&node]).unwrap();
                let x_distance = i64::try_from(x_distances[&node]).unwrap();
                let y_distance = i64::try_from(y_distances[&node]).unwrap();
                let x_numerator = first - x_distance + width_i64;
                let y_numerator = first - y_distance + height_i64;
                assert_eq!(x_numerator % 2, 0, "Invalid rectangle coordinates");
                assert_eq!(y_numerator % 2, 0, "Invalid rectangle coordinates");
                let x = i32::try_from(x_numerator / 2).unwrap();
                let y = i32::try_from(y_numerator / 2).unwrap();
                assert!(
                    x >= 0
                        && i64::from(x) <= width_i64
                        && y >= 0
                        && i64::from(y) <= height_i64,
                    "Invalid rectangle coordinates"
                );
                (node, (x, y))
            })
            .collect();

        assert_eq!(
            positions.values().collect::<HashSet<_>>().len(),
            self.g.node_count(),
            "Graph must be a dense rectangle"
        );
        for edge in self.g.edge_indices() {
            let (node1, node2) = self.g.edge_endpoints(edge).unwrap();
            let (x1, y1) = positions[&node1];
            let (x2, y2) = positions[&node2];
            assert_eq!(
                (x1 - x2).abs() + (y1 - y2).abs(),
                1,
                "Graph must be a dense rectangle"
            );
        }

        positions
    }
}

fn transform_positions(
    positions: &PositionMap,
    anchor_nodes: &[NodeIndex; 3],
    first_three: &[(i32, i32)],
) -> PositionMap {
    let source: Vec<(i32, i32)> = anchor_nodes
        .iter()
        .map(|node| {
            *positions
                .get(node)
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

    const NON_CONTIGUOUS_SAMPLE_INPUT: &str = "40-50
30-60,50
1-10,30
20-40,30,2
60-2,10
3-1
50-3";

    const RECTANGULAR_INPUT: &str = "1-4,2
4-5,3
5-6
2-3
3-6";

    fn rectangle_input(rows: usize, columns: usize) -> String {
        let mut lines = Vec::new();
        for y in 0..rows {
            for x in 0..columns {
                let id = y * columns + x + 1;
                let mut neighbors = Vec::new();
                if x + 1 < columns {
                    neighbors.push((id + 1).to_string());
                }
                if y + 1 < rows {
                    neighbors.push((id + columns).to_string());
                }
                if !neighbors.is_empty() {
                    lines.push(format!("{id}-{}", neighbors.join(",")));
                }
            }
        }
        lines.join("\n")
    }

    #[test]
    fn test_light_graph() {
        let lg = LightGraph::from_str(SAMPLE_INPUT);

        assert!(lg
            .g
            .contains_edge(lg.node_index(3), lg.node_index(1)));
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

        assert_eq!(*positions.get(&lg.node_index(7)).unwrap(), (2, 2));
    }

    #[test]
    fn test_non_contiguous_ids() {
        let lg = LightGraph::from_str(NON_CONTIGUOUS_SAMPLE_INPUT);

        assert_eq!(lg.g[lg.node_index(40)], 40);
        assert_eq!(lg.center(), 30);
        assert!(lg
            .g
            .contains_edge(lg.node_index(3), lg.node_index(1)));
        assert_eq!(
            lg.position_of(40, &[(0, 1), (2, 0), (0, 2)]),
            (2, 2)
        );
    }

    #[test]
    fn test_rectangular_position_of() {
        let lg = LightGraph::from_str(RECTANGULAR_INPUT);

        assert_eq!(
            lg.position_of(6, &[(10, 18), (11, 18), (11, 19)]),
            (11, 20)
        );
    }

    #[test]
    fn test_dense_rectangles() {
        for (rows, columns) in [(2, 2), (2, 5), (3, 5), (5, 3), (4, 6)] {
            let lg = LightGraph::from_str(&rectangle_input(rows, columns));
            let positions = lg.determine_positions();
            let rows_i32 = i32::try_from(rows).unwrap();
            let columns_i32 = i32::try_from(columns).unwrap();

            assert_eq!(positions.len(), rows * columns);
            assert_eq!(
                positions.values().collect::<HashSet<_>>().len(),
                rows * columns
            );
            let max_x = positions.values().map(|position| position.0).max().unwrap();
            let max_y = positions.values().map(|position| position.1).max().unwrap();
            assert!(
                (max_x + 1 == columns_i32 && max_y + 1 == rows_i32)
                    || (max_x + 1 == rows_i32 && max_y + 1 == columns_i32)
            );

            for edge in lg.g.edge_indices() {
                let (node1, node2) = lg.g.edge_endpoints(edge).unwrap();
                let (x1, y1) = positions[&node1];
                let (x2, y2) = positions[&node2];
                assert_eq!((x1 - x2).abs() + (y1 - y2).abs(), 1);
            }
        }
    }
}
