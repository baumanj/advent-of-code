// https://adventofcode.com/2026/day/1

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ids = vec![];

    for line in std::fs::read_to_string("input")?.lines() {
        ids.push(line.parse::<usize>()?)
    }

    println!("{}", part_1(&ids));

    Ok(())
}

/**
 * What do you get if you multiply together the three IDs which appear most often?
 */
fn part_1(ids: &[usize]) -> usize {
    let mut frequency_map = std::collections::HashMap::<usize, usize>::with_capacity(ids.len());

    for &id in ids {
        *frequency_map.entry(id).or_default() += 1;
    }

    let mut heap: std::collections::BinaryHeap<(usize, usize)> = frequency_map
        .into_iter()
        .map(|(val, cnt)| (cnt, val))
        .collect();

    let highest_freq_vals = std::iter::from_fn(|| heap.pop().map(|(_cnt, val)| val));

    highest_freq_vals.take(3).product::<usize>()
}

#[cfg(test)]
mod tests {

    use crate::part_1;

    #[test]
    fn example() {
        let ids = [
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        assert_eq!(part_1(&ids), 186276);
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
