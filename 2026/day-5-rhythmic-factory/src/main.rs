// https://adventofcode.com/2026/day/5

use std::collections::HashSet;

type ErrBox = Box<dyn std::error::Error>;

fn main() -> Result<(), ErrBox> {
    let program = std::fs::read_to_string("input")?;

    println!("{}", part_2(program.trim()));

    Ok(())
}

#[derive(Debug, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, display: usize) -> usize {
        match self {
            Button::Append(a) => display * 10 + a,
            Button::Multiply(a) => display * a,
            Button::Divide(a) => display / a,
            Button::Replace(from, to) => display.to_string().replace(from, to).parse().unwrap(),
            Button::Oct => format!("{display:o}").parse().unwrap(),
            Button::Bksp => {
                if display < 10 {
                    0
                } else {
                    let mut ds = display.to_string();
                    ds.pop();
                    ds.parse().unwrap()
                }
            }
        }
    }
}

struct Tokens<'a> {
    s: &'a str,
    ci: std::iter::Peekable<std::str::CharIndices<'a>>,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.ci.next().and_then(|(start, c)| {
            let cur_is_numeric = c.is_numeric();
            let mut end = start + 1;
            while self
                .ci
                .next_if(|(_, c)| c.is_numeric() == cur_is_numeric)
                .is_some()
            {
                end += 1;
            }
            self.s.get(start..end)
        })
    }
}

fn tokenize(button_str: &'_ str) -> Tokens<'_> {
    let s = button_str.trim_matches(['[', ']']);
    Tokens {
        s,
        ci: s.char_indices().peekable(),
    }
}

fn parse_button(button_str: &str) -> Button {
    match tokenize(button_str).collect::<Vec<_>>().as_slice() {
        ["oct"] => Button::Oct,
        ["bksp"] => Button::Bksp,
        ["*", num] => Button::Multiply(num.parse().unwrap()),
        ["/", num] => Button::Divide(num.parse().unwrap()),
        [num] => Button::Append(num.parse().unwrap()),
        [num_a, "->", num_b] => Button::Replace((*num_a).into(), (*num_b).into()),
        _ => unreachable!(),
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split(' ').map(parse_button).collect()
}

fn choose_with_replacement(n_items: usize, m_choices: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut current = vec![0; m_choices];
    let mut combinations = vec![current.clone()];
    'outer: loop {
        for i in 0..current.len() {
            if current[i] + 1 < n_items {
                current[i] += 1;
                for j in 0..i {
                    current[j] = 0;
                }
                combinations.push(current.clone());
                continue 'outer;
            }
        }
        break;
    }
    combinations.into_iter()
}

fn choose_up_to<const M: usize>(n_items: &[Button]) -> impl Iterator<Item = Vec<Button>> {
    let mut combinations: Vec<Vec<Button>> = vec![];
    for m in 1..=M {
        let idx_combos_iter = choose_with_replacement(n_items.len(), m);
        let but_combos_iter =
            idx_combos_iter.map(|idxs| idxs.into_iter().map(|i| n_items[i].clone()).collect());
        combinations.extend(but_combos_iter);
    }
    combinations.into_iter()
}

fn presses_to_display(presses: Vec<Button>) -> usize {
    presses
        .into_iter()
        .fold(0, |display, button| button.press(display))
}

/**
 * what is the sum of every [distinct] number reachable in at most three button presses?
 */
fn part_1(input: &str) -> usize {
    let buttons = parse_buttons(input);
    choose_up_to::<3>(&buttons)
        .map(presses_to_display)
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

fn reachable_in_one_press(buttons: &[Button], from_displays: HashSet<usize>) -> HashSet<usize> {
    from_displays
        .iter()
        .flat_map(|&display| {
            buttons.iter().filter_map(move |b| match b.press(display) {
                new_display @ 0..=9999 => Some(new_display),
                _ => None,
            })
        })
        .collect()
}

/**
 * With a display that show at most four digits, and if a if a button would cause the
 * value displayed by the screen to exceed four digits, that button instead does nothing,
 * what is the sum of every number reachable in any number of button presses?
 */
fn part_2(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut all_readchable = HashSet::from([0]);
    let mut new_numbers = all_readchable.clone();
    loop {
        new_numbers = &reachable_in_one_press(&buttons, new_numbers) - &all_readchable;
        if new_numbers.is_empty() {
            break;
        }
        all_readchable.extend(new_numbers.iter());
    }
    all_readchable.into_iter().sum()
}

#[cfg(test)]
mod tests {

    use crate::part_1;
    use crate::part_2;

    #[test]
    fn example() {
        for (f, expected) in [
            (part_1 as fn(&str) -> usize, 4268),
            (part_2 as fn(&str) -> usize, 35332647),
        ] {
            assert_eq!(f("[9] [*9] [/2] [1->9] [oct] [bksp]"), expected);
        }
    }
}
