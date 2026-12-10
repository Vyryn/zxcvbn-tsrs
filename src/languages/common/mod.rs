//! The data of zxcvbn-ts for every language: common passwords, diceware words and keyboard
//! layouts.

mod generated;

use crate::options::AdjacencyGraph;

/// The dictionaries: (name, words from the most common)
pub fn dictionaries() -> Vec<(String, Vec<&'static str>)> {
    generated::DICTIONARIES
        .iter()
        .map(|(name, text)| (name.to_string(), super::words(text)))
        .collect()
}

/// The keyboard layouts: (name, graph)
pub fn adjacency_graphs() -> Vec<(String, AdjacencyGraph)> {
    generated::ADJACENCY_GRAPHS
        .iter()
        .map(|(name, text)| (name.to_string(), parse_graph(text, str::to_owned)))
        .collect()
}

/// The keyboard layouts as embedded: (name, text for [`parse_graph`]). The options keep them
/// as they are and a `Zxcvbn` parses them straight into its own form.
pub(crate) fn embedded_graphs() -> &'static [(&'static str, &'static str)] {
    generated::ADJACENCY_GRAPHS
}

/// A layout written as a line per key: the key and its neighbours, tab separated, an empty
/// field for no neighbour. Each neighbour is made with `neighbour`.
pub(crate) fn parse_graph<T>(
    text: &str,
    neighbour: impl Fn(&str) -> T,
) -> Vec<(char, Vec<Option<T>>)> {
    // one pass over the bytes, faster than str::split for fields of one or two characters. A
    // tab or a newline is never part of a longer UTF-8 character, so each field is a str.
    let mut graph = Vec::new();
    let mut key: Option<char> = None;
    // every key of a layout has as many directions: the tabs of the first line
    let directions = text
        .bytes()
        .take_while(|&b| b != b'\n')
        .filter(|&b| b == b'\t')
        .count();
    let mut adjacents: Vec<Option<T>> = Vec::with_capacity(directions);
    let mut start = 0;
    let ends = text
        .bytes()
        .enumerate()
        .chain(std::iter::once((text.len(), b'\n')));
    for (end, byte) in ends {
        if byte != b'\t' && byte != b'\n' {
            continue;
        }
        let field = &text[start..end];
        start = end + 1;
        match key {
            None => key = field.chars().next(),
            Some(_) => adjacents.push((!field.is_empty()).then(|| neighbour(field))),
        }
        if byte == b'\n' {
            if let Some(key) = key.take() {
                graph.push((
                    key,
                    std::mem::replace(&mut adjacents, Vec::with_capacity(directions)),
                ));
            }
        }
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
