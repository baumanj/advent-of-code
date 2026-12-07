// https://adventofcode.com/2026/day/6

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result {
    let manual = std::fs::read_to_string("input")?;
    let coordinates = HashMap::from([("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))]);

    println!("{:?}", part_2(manual.trim(), &coordinates, "2026")?);

    Ok(())
}

type Id<'a> = &'a str;
type Connections<'a> = HashSet<Id<'a>>;
type Manual<'a> = HashMap<Id<'a>, Connections<'a>>;

fn fully_connect(input: &'_ str) -> Result<Manual<'_>> {
    let mut connections_by_id = Manual::new();
    for line in input.lines() {
        let mut tokens = line.split(['-', ',']);
        let id = tokens.next().ok_or("id missing")?;
        let connections = tokens.collect::<Connections>();
        connections_by_id.insert(id, connections);
    }

    let mut full_connections_by_id = connections_by_id.clone();

    for (id, connections) in connections_by_id {
        for id2 in connections.iter() {
            full_connections_by_id.entry(id2).or_default().insert(id);
        }
    }

    Ok(full_connections_by_id)
}

/**
 * What is the ID of the light which is exactly in the middle of the grid?
 */
#[allow(dead_code)]
fn part_1(manual: &'_ str) -> Result<Id<'_>> {
    let mut full_connections_by_id = fully_connect(manual)?;

    // Keep only maximally connected keys until there's only 1 left
    full_connections_by_id.retain(|_, connections| connections.len() == 4);
    while full_connections_by_id.len() > 1 {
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
    }

    full_connections_by_id
        .into_keys()
        .next()
        .ok_or("no exact middle".into())
}

/**
 * Once the lighting system is correctly positioned, what are the coordinates
 * of the light with given `id`?
 */
fn part_2(
    manual: &str,
    input_coordinates: &HashMap<Id, (usize, usize)>,
    query_id: Id,
) -> Result<(usize, usize)> {
    let connections_by_id = fully_connect(manual)?;

    // Find the corners and (non-corner) sides

    let (origin, origin_connections) = connections_by_id
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .map(|(id, connections)| (*id, connections))
        .ok_or("no corners!")?;

    let origin_connections: [Id; 2] = origin_connections
        .iter()
        .copied()
        .collect::<Vec<_>>()
        .as_slice()
        .try_into()?;
    let mut coordinates_by_id = HashMap::from([(origin, (0, 0)), (origin_connections[0], (0, 1))]);
    let mut side = vec![origin, origin_connections[0]];

    // fill in major offset = 0
    for minor_offset in 2.. {
        let [next_to_last, last] = [side[side.len() - 2], side[side.len() - 1]];
        let connections = &connections_by_id[last];
        match connections.len() {
            2 => break,
            3 => {
                let next = connections
                    .iter()
                    .find(|&&id| id != next_to_last && connections_by_id[id].len() != 4)
                    .unwrap();
                side.push(next);
                coordinates_by_id.insert(next, (0, minor_offset));
            }
            _ => unreachable!(),
        }
    }

    let mut grid = vec![side.clone()];

    for major_offset in 1.. {
        let major_offset_predecessor = side[0]; // (major_offset - 1, 0)
        if let Some(first) = connections_by_id[major_offset_predecessor]
            .iter()
            .find(|&id| !coordinates_by_id.contains_key(id))
        {
            side[0] = first;
            coordinates_by_id.insert(first, (major_offset, 0));
            for minor_offset in 1.. {
                let minor_offset_predecessor = side[minor_offset - 1];
                if let Some(major_offset_predecessor) = side.get(minor_offset) {
                    let mut common_connections = connections_by_id[minor_offset_predecessor]
                        .intersection(&connections_by_id[major_offset_predecessor]);
                    let next = common_connections
                        .find(|&id| !coordinates_by_id.contains_key(id))
                        .unwrap();
                    side[minor_offset] = next;
                    coordinates_by_id.insert(next, (major_offset, minor_offset));
                } else {
                    grid.push(side.clone());
                    break;
                }
            }
        } else {
            break;
        }
    }

    let desired = delta(input_coordinates["1"], input_coordinates["2"]);
    let mut current = delta(coordinates_by_id["1"], coordinates_by_id["2"]);

    let desired_magnitudes = (desired.0 .1, desired.1 .1);
    let current_magnitudes = (current.0 .1, current.1 .1);

    if desired_magnitudes != current_magnitudes {
        // transpose
        for (major, minor) in coordinates_by_id.values_mut() {
            std::mem::swap(major, minor);
        }
        let (major, minor) = current;
        current = (minor, major);
        assert!(desired_magnitudes == (current.0 .1, current.1 .1));
    }

    let desired_ordering: (Ordering, Ordering) = (desired.0 .0, desired.1 .0);
    let current_ordering: (Ordering, Ordering) = (current.0 .0, current.1 .0);

    let flip_major = desired_ordering.0 != current_ordering.0;
    let flip_minor = desired_ordering.1 != current_ordering.1;

    if flip_major || flip_minor {
        for (major, minor) in coordinates_by_id.values_mut() {
            if flip_major {
                *major = grid.len() - 1 - *major;
            }
            if flip_minor {
                *minor = grid[0].len() - 1 - *minor;
            }
        }
    }

    let (major_translation, minor_translation) =
        delta(coordinates_by_id["1"], input_coordinates["1"]);

    if major_translation.1 != 0 || minor_translation.1 != 0 {
        for (major, minor) in coordinates_by_id.values_mut() {
            match major_translation.0 {
                Ordering::Less => *major += major_translation.1,
                Ordering::Greater => *major -= major_translation.1,
                Ordering::Equal => (),
            }
            match minor_translation.0 {
                Ordering::Less => *minor += minor_translation.1,
                Ordering::Greater => *minor -= minor_translation.1,
                Ordering::Equal => (),
            }
        }
    }

    coordinates_by_id
        .get(query_id)
        .copied()
        .ok_or("missing id".into())
}

fn delta(one: (usize, usize), two: (usize, usize)) -> ((Ordering, usize), (Ordering, usize)) {
    let major_ordering = one.0.cmp(&two.0);
    let major_magnitude = if major_ordering == Ordering::Less {
        two.0 - one.0
    } else {
        one.0 - two.0
    };

    let minor_ordering = one.1.cmp(&two.1);
    let minor_magnitude = if minor_ordering == Ordering::Less {
        two.1 - one.1
    } else {
        one.1 - two.1
    };

    (
        (major_ordering, major_magnitude),
        (minor_ordering, minor_magnitude),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    const INPUTS: [&str; 2] = [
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
O-P"];

    #[test]
    fn example() {
        for manual in &INPUTS {
            assert_eq!(super::part_1(manual).unwrap(), "6");
        }
    }

    #[test]
    fn part_2() {
        let coordinates = HashMap::from([("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))]);

        assert_eq!(
            super::part_2(INPUTS[0], &coordinates, "6").unwrap(),
            (11, 21)
        );
        assert_eq!(
            super::part_2(INPUTS[0], &coordinates, "7").unwrap(),
            (12, 22)
        );
    }
}
