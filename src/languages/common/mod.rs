//! The data of zxcvbn-ts for every language: common passwords, diceware words and keyboard
//! layouts.

mod generated;

use crate::options::AdjacencyGraph;

/// The dictionaries: (name, words from the most common)
pub fn dictionaries() -> Vec<(String, Vec<String>)> {
    generated::DICTIONARIES
        .iter()
        .map(|(name, text)| (name.to_string(), super::words(text)))
        .collect()
}

/// The keyboard layouts: (name, graph)
pub fn adjacency_graphs() -> Vec<(String, AdjacencyGraph)> {
    generated::ADJACENCY_GRAPHS
        .iter()
        .map(|(name, keys)| {
            let graph = keys
                .iter()
                .map(|(key, adjacents)| {
                    (
                        *key,
                        adjacents.iter().map(|a| a.map(str::to_string)).collect(),
                    )
                })
                .collect();
            (name.to_string(), graph)
        })
        .collect()
}
