fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::fs::read_to_string("input")?;

    println!("{}", part_1(&mut program.trim().lines()));

    Ok(())
}

/**
 * What is the total number of required instructions?
 */
fn part_1<'a>(barcodes: impl Iterator<Item = &'a str>) -> usize {
    barcodes.map(|bc| printer_input(bc).len()).sum()
}

#[derive(Debug)]
enum MatchResult {
    NeedLongerInput,
    ReplaceQuestionWith(usize, char),
    Success,
}

fn matches_with_repetition(printer_input: &[char], barcode: &str) -> MatchResult {
    assert!(!printer_input.is_empty());

    for (idx, (&pi, bc)) in printer_input
        .iter()
        .cycle()
        .zip(barcode.chars())
        .enumerate()
    {
        if bc == '?' || pi == bc {
            continue;
        } else if pi == '?' {
            return MatchResult::ReplaceQuestionWith(idx % printer_input.len(), bc);
        } else {
            return MatchResult::NeedLongerInput;
        }
    }

    MatchResult::Success
}

fn printer_input(barcode: &str) -> String {
    let mut x = vec![];
    // apply literals, until matching with repetition succeeds
    for c in barcode.chars() {
        x.push(c);
        // println!("x: {:?}", &x);
        match matches_with_repetition(&x, &barcode) {
            MatchResult::NeedLongerInput => continue,
            MatchResult::ReplaceQuestionWith(..) => {
                let mut x2 = x.clone();
                loop {
                    match matches_with_repetition(&x2, &barcode) {
                        MatchResult::ReplaceQuestionWith(idx, c) => x2[idx] = c,
                        MatchResult::NeedLongerInput => break,
                        MatchResult::Success => return x2.into_iter().collect(),
                    }
                    // println!("x2: {:?}", &x);
                }
            }
            MatchResult::Success => return x.into_iter().collect(),
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {

    use crate::printer_input;

    const EXAMPLES: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn examples() {
        for (barcode, min_instructions) in EXAMPLES {
            assert_eq!(printer_input(barcode).len(), min_instructions);
        }
    }

    #[test]
    fn sum() {
        assert_eq!(
            EXAMPLES
                .map(|(barcode, _)| crate::printer_input(barcode).len())
                .into_iter()
                .sum::<usize>(),
            16
        );
    }
}
