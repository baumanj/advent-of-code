// https://adventofcode.com/2026/day/7

use std::collections::HashMap;
use std::ops::Add;
use std::ops::Range;

fn main() {
    let instructions = std::fs::read_to_string("input").unwrap();

    println!("{:?}", part_1(instructions.trim()));
}

type Name<'a> = &'a str;
type Delta = (isize, isize);
#[derive(Debug, Clone, PartialEq)]
struct Coordinates(isize, isize);

enum Description<'a> {
    OffsetFrom(Delta, Name<'a>),
    At(Coordinates),
    Between(Range<Name<'a>>),
}

fn parse_isize_duple(s: &str) -> Option<(isize, isize)> {
    let mut nums = s.split(',').map(str::parse::<isize>);
    match (nums.next(), nums.next(), nums.next()) {
        (Some(Ok(x)), Some(Ok(y)), None) => Some((x, y)),
        _ => None,
    }
}

// Not sure why I can't get this to work via FromStr
// https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=9a7ebea31197dbd81bff8774c5848df2
fn parse_desc(s: &str) -> Result<Description<'_>, &'static str> {
    if let Some(coord_str) = s.strip_prefix("at ") {
        parse_isize_duple(coord_str)
            .map(|(x, y)| Description::At(Coordinates(x, y)))
            .ok_or("expected <coordinates>")
    } else if let Some(name_range_str) = s.strip_prefix("between ") {
        let mut names = name_range_str.split(" and ");
        match (names.next(), names.next(), names.next()) {
            (Some(n1), Some(n2), None) => Ok(Description::Between(n1..n2)),
            _ => Err("expected <name> and <name>"),
        }
    } else {
        let mut delta_and_name = s.split(" from ");
        let err: &'static str = "expected <offset> from <name>";
        match (
            delta_and_name.next(),
            delta_and_name.next(),
            delta_and_name.next(),
        ) {
            (Some(delta_str), Some(name), None) => parse_isize_duple(delta_str)
                .map(|delta| Description::OffsetFrom(delta, name))
                .ok_or(err),
            _ => Err(err),
        }
    }
}

impl Add<Delta> for Coordinates {
    type Output = Self;

    fn add(self, (dx, dy): Delta) -> Self {
        let Self(x, y) = self;
        Self(x + dx, y + dy)
    }
}

impl Coordinates {
    fn between(Self(x, y): &Self, Self(x2, y2): &Self) -> Self {
        Self((x + x2) / 2, (y + y2) / 2)
    }
}

fn resolve(name: Name, instructions: &HashMap<Name, Description>) -> Coordinates {
    match &instructions[name] {
        Description::Between(Range { start, end }) => {
            Coordinates::between(&resolve(start, instructions), &resolve(end, instructions))
        }
        Description::At(coordinates) => coordinates.clone(),
        Description::OffsetFrom(offset, name) => resolve(name, instructions) + *offset,
    }
}

fn parse_instructions(instructions: &str) -> HashMap<Name<'_>, Description<'_>> {
    instructions
        .lines()
        .map(|l| {
            let mut split = l.split(" is ");
            let name = split.next().unwrap();
            let description = split.next().map(|s| parse_desc(s).unwrap()).unwrap();
            (name, description)
        })
        .collect()
}

/**
 * What are the coordinates of the SHOVEL?
 */
fn part_1(instructions: &str) -> Coordinates {
    resolve("SHOVEL", &parse_instructions(instructions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let instructions = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        assert_eq!(part_1(instructions), Coordinates(10185, 13797));
    }
}
