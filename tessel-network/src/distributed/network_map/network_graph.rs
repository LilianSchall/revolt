use std::collections::BinaryHeap;
use std::cmp::Ordering;
use crate::network::NodeInfo;
use super::edge_matrix::EdgeMatrix;

pub struct NetworkGraph {
    nodes: Vec<NodeInfo>,
    edges: EdgeMatrix,
}

impl NetworkGraph {
    pub fn new() -> Self {
        NetworkGraph {
            nodes: Vec::new(),
            edges: EdgeMatrix::new(0),
        }
    }

    pub fn add_node(&mut self, node: NodeInfo) {
        self.nodes.push(node);
        self.edges.add_node();
    }

    pub fn update_ping(&mut self, from: usize, to: usize, ping: u16) {
        self.edges.set_ping(from, to, ping);
        self.edges.set_ping(to, from, ping);
    }

    pub fn set_edge(&mut self, from: usize, to: usize, exists: bool) {
        self.edges.set_edge(from, to, exists);
    }

    pub fn has_edge(&self, from: usize, to: usize) -> bool {
        self.edges.has_edge(from, to)
    }

    pub fn compute_shortest_path(&self, start: usize, end: usize) -> Option<Vec<usize>> {

        let n = self.nodes.len();
        if start >= n || end >= n {
            return None;
        }

        #[derive(Eq, PartialEq)]
        struct State {
            cost: u16,
            node: usize,
        }

        impl Ord for State {
            fn cmp(&self, other: &Self) -> Ordering {
                other.cost.cmp(&self.cost)
                    .then_with(|| self.node.cmp(&other.node))
            }
        }

        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut dist = vec![u16::MAX; n];
        let mut prev = vec![None; n];
        let mut pq = BinaryHeap::new();

        dist[start] = 0;
        pq.push(State { cost: 0, node: start });

        while let Some(State { cost, node }) = pq.pop() {
            if cost > dist[node] {
                continue;
            }
            if node == end {
                break;
            }

            for next in 0..n {
                if self.has_edge(node, next) {
                    if let Some(ping) = self.edges.get_ping(node, next) {
                        if let Some(next_cost) = dist[node].checked_add(ping) {
                            if next_cost < dist[next] {
                                dist[next] = next_cost;
                                prev[next] = Some(node);
                                pq.push(State { cost: next_cost, node: next });
                            }
                        }
                    }
                }
            }
        }

        if dist[end] == u16::MAX {
            return None;
        }

        let mut path = vec![end];
        let mut current = end;
        while let Some(p) = prev[current] {
            path.push(p);
            current = p;
        }
        path.reverse();
        Some(path)
    }
}