use itertools::Itertools;
use regex::Regex;
use std::cmp::min;
use std::collections::hash_map::HashMap;
use std::collections::hash_set::HashSet;

pub fn solve(input: &str) -> i64 {
    let initial_matrix = parse_lights(input);

    panic!("No match.")
}

type Node = String;
type AdjMatrix = HashMap<Node, HashMap<Node, i32>>;

pub fn parse_lights(int: &str) -> AdjMatrix {
    let mut adj_matrix = AdjMatrix::new();

    TODO;

    return adj_matrix;
}

fn _build_closure(initial: &AdjMatrix) -> AdjMatrix {
    let mut closure = initial.clone();
    for node in initial.keys() {
        _fill_closure_from_node(&mut closure, initial, node, &HashSet::new());
    }
    return closure;
}

fn _fill_closure_from_node<'a>(
    closure: &mut AdjMatrix,
    initial: &AdjMatrix,
    node: &Node,
    seen: &HashSet<Node>,
) {
    let adj_seen: HashSet<Node> = seen
        .union(&HashSet::from([node.clone()]))
        .cloned()
        .collect();
    for adjacent_node in initial.get(node).unwrap().keys() {
        if !seen.contains(adjacent_node) {
            _fill_closure_from_node(closure, initial, adjacent_node, &adj_seen);
        }

        // Update distances from node to transitive neighbor nodes.
        let mut node_closure = closure.get(node).unwrap().clone();
        for (indirect_node, indirect_dist) in closure.get(adjacent_node).unwrap() {
            if indirect_node == node {
                continue;
            }

            let current_dist = match node_closure.get(indirect_node) {
                Some(&d) => d,
                _ => i32::MAX,
            };
            let new_dist = min(indirect_dist + 1, current_dist);
            node_closure.insert(indirect_node.clone(), new_dist);

            // All edges are bidirectional, so update the other direction too.
            let mut indirect_closure = closure.get_mut(indirect_node).unwrap();
            indirect_closure.insert(node.clone(), new_dist);
        }

        for 
    }
}
