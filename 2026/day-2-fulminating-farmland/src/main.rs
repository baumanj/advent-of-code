fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("input")?;

    println!("{}", part_1(&program.trim()));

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

#[cfg(test)]
mod tests {

    #[test]
    fn examples() {
        assert_eq!(crate::part_1("roygbv"), 11);
        assert_eq!(crate::part_1("vbgyor"), 30);
        assert_eq!(crate::part_1("vvvvvv"), 35);
    }
}
