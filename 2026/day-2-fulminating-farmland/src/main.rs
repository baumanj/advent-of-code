fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("input")?;

    println!("{}", part_2(&program.trim()));

    Ok(())
}

/**
 * Starting at a red waypoint, what distance would the program cause the robot to travel?
 */
fn part_1(program: &str) -> usize {
    let mut distance = 0;
    // skip 1 b/c we start at red, but must travel to the _next_
    let mut waypoints = ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().cycle().skip(1);

    for instruction in program.chars() {
        loop {
            distance += 1;
            if waypoints.next() == Some(instruction) {
                break;
            }
        }
    }

    distance
}

/**
 * Use the Elves' trick to rearrange the instructions in the program. Starting
 * at a red waypoint, what distance would the rearranged program cause the
 * robot to travel?
 */
fn part_2(program: &str) -> usize {
    // Repeating instructions maximizes distance, so sort the input.
    // Start with r since that is the initial waypoint, then proceed
    // in reverse waypoint order to maximize distance.
    let mut instructions: Vec<_> = program.chars().collect();
    instructions.sort_by_key(|&c| "rvbgyo".chars().position(|c2| c == c2));
    part_1(&instructions.into_iter().collect::<String>())
}

#[cfg(test)]
mod tests {

    #[test]
    fn part_1_examples() {
        assert_eq!(crate::part_1("roygbv"), 11);
        assert_eq!(crate::part_1("vbgyor"), 30);
        assert_eq!(crate::part_1("vvvvvv"), 35);
    }

    #[test]
    fn part_2_examples() {
        assert_eq!(crate::part_2("vrvbvg".into()), 33);
        assert_eq!(crate::part_2("groovyyoyo".into()), 55);
        assert_eq!(crate::part_2("roygbvroygbvroygbv".into()), 103);
    }
}
