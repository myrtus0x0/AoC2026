use std::collections::HashSet;

struct Button {
    apply: Box<dyn Fn(u32) -> u32>,
}

impl Button {
    fn new(button_input: &str) -> Option<Self> {
        let body = button_input.strip_prefix('[')?.strip_suffix(']')?;
        // handle multiplicatoin case
        if let Some(digits) = body.strip_prefix('*') {
            let operand = digits.parse::<u32>().ok()?;

            Some(Self {
                apply: Box::new(move |current_val| current_val * operand),
            })
        // handle division
        } else if let Some(digits) = body.strip_prefix('/') {
            let operand = digits.parse::<u32>().ok()?;
            Some(Self {
                apply: Box::new(move |current_val| current_val / operand),
            })
        // convert to octal int
        } else if body == "oct" {
            Some(Self {
                apply: Box::new(move |current_val| {
                    let octal_digits = format!("{current_val:o}");
                    octal_digits.parse::<u32>().unwrap()
                }),
            })
        // backspace
        } else if body == "bksp" {
            Some(Self {
                apply: Box::new(move |current_val| {
                    let mut digits = current_val.to_string();
                    digits.pop();
                    digits.parse::<u32>().unwrap_or(0)
                }),
            })
        // replace logic
        } else if let Some((from, to)) = body.split_once("->") {
            let from = from.to_owned();
            let to = to.to_owned();
            Some(Self {
                apply: Box::new(move |current_val| {
                    let mut digits = current_val.to_string();
                    digits = digits.replace(from.as_str(), to.as_str());
                    digits.parse::<u32>().unwrap()
                }),
            })
        } else if let Ok(parsed_int) = body.parse::<u32>() {
            let suffix = parsed_int.to_string();
            Some(Self {
                apply: Box::new(move |current_val| {
                    let mut digits = current_val.to_string();
                    digits.push_str(&suffix);
                    digits.parse::<u32>().unwrap()
                }),
            })
        } else {
            None
        }
    }
}

fn recursive_calculator(results: &mut HashSet<u32>, buttons: &[Button], current_val: u32) {
    if !results.insert(current_val) {
        return;
    }

    for b in buttons {
        let next = (b.apply)(current_val);
        if next <= 9999 {
            recursive_calculator(results, buttons, next);
        }
    }
}

fn part2(src_info: &str) -> u32 {
    let mut buttons = vec![];
    let mut results = HashSet::new();

    for token in src_info.split_whitespace() {
        if let Some(button) = Button::new(token) {
            buttons.push(button);
        };
    }

    recursive_calculator(&mut results, &buttons, 0);

    results.iter().sum()
}

fn main() {
    let input = include_str!("../puzzle");
    let answer = part2(input);
    dbg!(answer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_correct() {
        let result = part2("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(result, 35332647);
    }
}
