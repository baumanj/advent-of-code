// https://adventofcode.com/2026/day/1

use std::collections::BinaryHeap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ids = vec![];

    for line in std::fs::read_to_string("input")?.lines() {
        ids.push(line.parse::<usize>()?)
    }

    println!("{}", part_2(&ids));

    Ok(())
}

/**
 * `cnt_map` is applied to the count before insertion into the heap to control sorting
 */
fn product_of_top_3_vals<T>(ids: &[usize], cnt_map: impl Fn(usize) -> T) -> usize
where
    T: std::cmp::Ord,
{
    let mut frequency_map = std::collections::HashMap::<usize, usize>::with_capacity(ids.len());

    for &id in ids {
        *frequency_map.entry(id).or_default() += 1;
    }

    let mut heap: BinaryHeap<(T, usize)> = frequency_map
        .into_iter()
        .map(|(val, cnt)| (cnt_map(cnt), val))
        .collect();

    let highest_freq_vals = std::iter::from_fn(|| heap.pop().map(|(_cnt, val)| val));

    highest_freq_vals.take(3).product::<usize>()
}

/**
 * What do you get if you multiply together the three IDs which appear most often?
 */
#[allow(dead_code)]
fn part_1(ids: &[usize]) -> usize {
    product_of_top_3_vals(ids, std::convert::identity)
}

/**
 * What do you get if you multiply together the three IDs which appear least often?
 */
fn part_2(ids: &[usize]) -> usize {
    product_of_top_3_vals(ids, |cnt| std::cmp::Reverse(cnt))
}

#[cfg(test)]
mod tests {

    use crate::part_1;
    use crate::part_2;

    #[test]
    fn example() {
        let ids = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(part_1(&ids), 186276);
        assert_eq!(part_2(&ids), 193050);
    }

    #[test]
    fn fewer_than_3() {
        let ids = [2, 3];

        assert_eq!(part_1(&ids), 6);
    }

    #[test]
    fn empty() {
        assert_eq!(part_1(&[]), 1);
    }
}
