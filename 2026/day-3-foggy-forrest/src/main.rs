// https://adventofcode.com/2026/day/3

use std::fs;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let board = Board::from(fs::read_to_string("input")?.as_ref());
    println!("{}", board.part_2());

    Ok(())
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Point {
    y: usize,
    x: usize,
}

/**
 * Given starting point and how long the side is before and after 90° turn,
 * return other 3 points, or None if any coords end up negative
 */
fn other_points(top_left: Point, before_len: usize, after_len: usize) -> Option<Vec<Point>> {
    let top_right = Point {
        // +X/+Y
        x: top_left.x + before_len,
        y: top_left.y + after_len,
    };

    let bottom_right = Point {
        // +Y/-X
        y: top_right.y + before_len,
        x: top_right.x.checked_sub(after_len)?,
    };

    let botom_left = Point {
        // -X/-Y
        x: bottom_right.x.checked_sub(before_len)?,
        y: bottom_right.y.checked_sub(after_len)?,
    };

    assert_eq!(
        top_left,
        Point {
            // -Y/+X
            y: botom_left.y - before_len,
            x: botom_left.x + after_len
        }
    );

    Some(vec![top_right, bottom_right, botom_left])
}

struct Board {
    rows: Vec<Vec<bool>>,
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.rows {
            for &col in row {
                write!(f, "{}", if col { '#' } else { '.' })?;
            }
            writeln!(f)?;
        }
        writeln!(f)
    }
}

impl Board {
    #[allow(dead_code)]
    fn print_square(&self, top_left: Point, other_points: &[Point]) {
        let mut rows = vec![vec![false; self.rows[0].len()]; self.rows.len()];
        rows[top_left.y][top_left.x] = true;
        for p in other_points {
            rows[p.y][p.x] = true;
        }
        println!("{}", Board { rows });
    }

    #[allow(dead_code)]
    fn part_1(self) -> usize {
        let mut square_count = 0;
        // for each top-left, check for squares of side-len 1..

        for (y, top_row) in self.rows.iter().enumerate() {
            for (x, is_tree) in top_row.iter().enumerate() {
                if *is_tree {
                    // eprintln!("{y}, {x} is tree");
                    for side_len in 1.. {
                        if let Some(bottom_row) = self.rows.get(y + side_len) {
                            let bottom_right = bottom_row.get(x + side_len);
                            match bottom_right {
                                Some(true) => {
                                    match (top_row.get(x + side_len), bottom_row.get(x)) {
                                        (Some(true), Some(true)) => {
                                            // eprintln!("side_len {side_len} is square");
                                            square_count += 1;
                                        }
                                        (None, _) | (_, None) => unreachable!(),
                                        _ => continue,
                                    }
                                }
                                Some(false) => continue,
                                None => {
                                    // eprintln!("Col {x} + {side_len} does not exist");
                                    break;
                                }
                            }
                        } else {
                            // eprintln!("Row {y} + {side_len} does not exist");
                            break;
                        }
                    }
                }
            }
        }

        square_count
    }

    fn get(&self, Point { x, y }: Point) -> Option<bool> {
        self.rows.get(y).and_then(|row| row.get(x)).copied()
    }

    fn part_2(self) -> usize {
        // println!("{self}");
        let mut square_count = 0;
        // for each top-left, check for squares of side-len 1..

        for (y, top_row) in self.rows.iter().enumerate() {
            for (x, is_tree) in top_row.iter().enumerate() {
                if *is_tree {
                    let top_left = Point { y, x };
                    // println!("{top_left:?} is tree");
                    for side_len in 1..self.rows.len() {
                        for turn_after in 1..=side_len {
                            let (before_len, after_len);
                            if side_len > turn_after {
                                after_len = side_len - turn_after;
                                before_len = side_len - after_len;
                            } else {
                                after_len = 0;
                                before_len = side_len;
                            }

                            // println!("{side_len}, {turn_after}, {before_len}, {after_len}");

                            if let Some(other_points) =
                                other_points(top_left, before_len, after_len)
                            {
                                if other_points.iter().all(|p| self.get(*p) == Some(true)) {
                                    // println!("{side_len}, {:?}, {:?}", top_left, &other_points);
                                    // self.print_square(top_left, &other_points);
                                    square_count += 1;
                                }
                            } else {
                                continue;
                            }
                        }
                    }
                }
            }
        }

        square_count
    }
}

impl From<&str> for Board {
    fn from(s: &str) -> Self {
        fn widest_line(s: &str) -> usize {
            s.lines().map(str::len).max().unwrap()
        }

        let width = widest_line(s);
        let height = s.lines().count();
        let mut rows = vec![vec![false; width]; height];

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                match c {
                    b'#' => rows[y][x] = true,
                    b'.' => continue,
                    _ => unreachable!(),
                }
            }
        }

        Board { rows }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {
        let board = Board::from(fs::read_to_string("input").unwrap().as_ref());
        assert_eq!(359, board.part_1());
    }

    #[test]
    fn one_1() {
        #[rustfmt::skip]
        let input ="
#...#
.....
.....
.....
#...#";

        test_with(input, Board::part_1, 1);
    }

    #[test]
    fn one_2() {
        #[rustfmt::skip]
        let input ="
.#..#
.....
.....
.#..#
.....";
        test_with(input, Board::part_1, 1);
    }

    #[test]
    fn one_3() {
        #[rustfmt::skip]
        let input ="
.....
.....
.##..
.##..
.....";
        test_with(input, Board::part_1, 1);
    }

    #[test]
    fn one_4() {
        #[rustfmt::skip]
        let input ="
#.###
.##.#
##.##
.#.#.
.##.#";
        test_with(input, Board::part_1, 1);
    }

    fn test_with(
        board_str: &'static str,
        square_count: impl FnOnce(Board) -> usize,
        expected: usize,
    ) {
        let input = board_str.trim();
        let board = Board::from(input);
        assert_eq!(expected, square_count(board));
    }

    #[test]
    fn one_5() {
        #[rustfmt::skip]
        let input = "
#...#
.....
.....
.....
#...#";
        test_with(input, Board::part_2, 1);
    }

    #[test]
    fn one_6() {
        #[rustfmt::skip]
        let input = "
#...#
.....
.....
.....
#...#";
        test_with(input, Board::part_2, 1);
    }

    #[test]
    fn one_7() {
        #[rustfmt::skip]
        let input = "
.#...
....#
.....
#....
...#.";
        test_with(input, Board::part_2, 1);
    }

    #[test]
    fn one_8() {
        #[rustfmt::skip]
        let input = "
..#..
.....
#...#
.....
..#..";
        test_with(input, Board::part_2, 1);
    }

    #[test]
    fn one_9() {
        #[rustfmt::skip]
        let input = "
....#..
.......
#......
.......
......#
.......
..#....";
        test_with(input, Board::part_2, 1);
    }

    #[test]
    fn two_1() {
        #[rustfmt::skip]
        let input = "
#..#
.##.
.##.
#..#";
        test_with(input, Board::part_1, 2);
    }

    #[test]
    fn two_2() {
        #[rustfmt::skip]
        let input = "
#...#
.....
..#.#
.....
#.#.#";
        test_with(input, Board::part_1, 2);
    }

    #[test]
    fn two_3() {
        #[rustfmt::skip]
        let input = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        test_with(input, Board::part_1, 2);
    }

    #[test]
    fn two_4() {
        #[rustfmt::skip]
        let input = "
.##..
.##.#
.....
#.##.
..##.";
        test_with(input, Board::part_1, 2);
    }

    #[test]
    fn five() {
        #[rustfmt::skip]
        let input = "
#.#.#
.....
#.#.#
.....
#.#.#";
        test_with(input, Board::part_1, 5);

        let input = "
#.###
.##.#
##.##
.#.#.
.##.#";
        test_with(input, Board::part_2, 5);
    }
    #[test]
    fn six() {
        for input in &[
            "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        ] {
            test_with(input, Board::part_2, 6);
        }
    }

    #[test]
    fn thirty() {
        #[rustfmt::skip]
        let input ="
#####
#####
#####
#####
#####";
        test_with(input, Board::part_1, 30);
    }

    #[test]
    fn one_ninety_six() {
        #[rustfmt::skip]
        let input ="
#######
#######
#######
#######
#######
#######
#######";
        test_with(input, Board::part_2, 196);
    }
}
