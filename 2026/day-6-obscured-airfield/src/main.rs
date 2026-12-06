// https://adventofcode.com/2026/day/6

use std::collections::{HashMap, HashSet};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result {
    let manual = std::fs::read_to_string("input")?;

    println!("{}", part_1(manual.trim())?);

    Ok(())
}

/**
 * What is the ID of the light which is exactly in the middle of the grid?
 */
fn part_1(manual: &str) -> Result<&str> {
    // exactly in the middle means the furthest from the corners
    // fully connect, keep only most connected
    let mut connections_by_id = HashMap::new();
    for line in manual.lines() {
        let mut tokens = line.split(['-', ',']);
        let id = tokens.next().ok_or("id missing")?;
        let connections = tokens.collect::<HashSet<_>>();
        connections_by_id.insert(id, connections);
    }

    // println!("connections_by_id: {connections_by_id:?}");
    let mut full_connections_by_id = connections_by_id.clone();

    for (id, connections) in connections_by_id {
        for id2 in connections.iter() {
            full_connections_by_id.entry(id2).or_default().insert(id);
        }
    }

    // Keep only maximally connected keys until there's only 1 left
    full_connections_by_id.retain(|_, connections| connections.len() == 4);
    while dbg!(full_connections_by_id.len()) > 1 {
        let fully_present_ids = full_connections_by_id
            .iter()
            .filter(|(_, connections)| {
                connections
                    .iter()
                    .all(|id| full_connections_by_id.contains_key(id))
            })
            .map(|(&id, _)| id)
            .collect::<Vec<_>>();
        full_connections_by_id.retain(|id, _| fully_present_ids.contains(id));
        // println!("full_connections_by_id: {full_connections_by_id:?}")
    }

    full_connections_by_id
        .into_keys()
        .next()
        .ok_or("no exact middle".into())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn example() {
        let manuals = [
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            "A-B,F
B-C,7
C-D,5
D-E,2
E-G
F-7,H
7-5,8
5-2,6
2-G,9
G-I
H-8,J
8-6,3
6-9,1
9-I,4
I-K
J-3,L
3-1,M
1-4,N
4-K,O
K-P
L-M
M-N
N-O
O-P",
        ];
        for manual in manuals {
            assert_eq!(part_1(manual).unwrap(), "6");
        }
    }
}

// 7-5,8
// 5-7,2
// 2-9,5
// 3-1,8
// 4-1,9
// 8-7,6,9
// 9-2,4,6
// 1-3,4,6
// 6-8,5,9,1

//                                  A-B-C-D-E
//                                  | | | | |
//                                  F-7-5-2-G
//                                  | | | | |
//                                  H-8-6-9-I
//                                  | | | | |
//                                  J-3-1-4-K
//                                  | | | | |
//                                  L-M-N-O-P

// A, E, L, P: 2
// B,C,D,E,F,G,H,I,J,K,M,N,O: 3
// 7,5,2,8,6,9,3,1,4: 4
