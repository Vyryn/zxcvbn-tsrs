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
        .map(|(name, text)| (name.to_string(), parse_graph(text)))
        .collect()
}

/// A layout written as a line per key: the key and its neighbours, tab separated, an empty
/// field for no neighbour
fn parse_graph(text: &str) -> AdjacencyGraph {
    // sized up front, growing them as they fill took most of the time to build the graphs
    let mut graph = AdjacencyGraph::with_capacity(text.lines().count());
    for line in text.lines() {
        let mut fields = line.split('\t');
        let Some(key) = fields.next().and_then(|key| key.chars().next()) else {
            continue;
        };
        let mut adjacents = Vec::with_capacity(line.matches('\t').count());
        adjacents.extend(fields.map(|field| (!field.is_empty()).then(|| field.to_string())));
        graph.push((key, adjacents));
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::adjacency_graphs;
    use crate::options::AdjacencyGraph;

    #[test]
    fn qwerty_neighbours() {
        let graphs = adjacency_graphs();
        let names: Vec<&str> = graphs.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "azerty",
                "dvorak",
                "jcuken",
                "keypad",
                "keypadMac",
                "qwerty",
                "qwertz"
            ]
        );
        let qwerty = &graphs[5].1;
        assert_eq!(qwerty.len(), 94);
        let neighbours = |graph: &AdjacencyGraph, key: char| -> Vec<Option<String>> {
            graph.iter().find(|(k, _)| *k == key).unwrap().1.clone()
        };
        let a = neighbours(qwerty, 'a');
        let a: Vec<Option<&str>> = a.iter().map(|n| n.as_deref()).collect();
        assert_eq!(
            a,
            [None, Some("qQ"), Some("wW"), Some("sS"), Some("zZ"), None]
        );
        let five = neighbours(&graphs[3].1, '5');
        let five: Vec<Option<&str>> = five.iter().map(|n| n.as_deref()).collect();
        assert_eq!(
            five,
            [
                Some("4"),
                Some("7"),
                Some("8"),
                Some("9"),
                Some("6"),
                Some("3"),
                Some("2"),
                Some("1")
            ]
        );
    }
}
