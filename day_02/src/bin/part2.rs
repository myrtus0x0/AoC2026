fn part1(src_info: &str) -> u32 {
    let mut res: u32 = 0;
    let mut position = 0;
    let cycle = "roygbv";
    let mut src_info_str: String = src_info
        .chars()
        .filter(|character| cycle.contains(*character))
        .collect();

    while !src_info_str.is_empty() {
        let (best_option, next_remaining) = find_greatest_jump(&src_info_str, position);
        src_info_str = next_remaining;

        loop {
            position = (position + 1) % cycle.len();
            res += 1;

            if cycle.as_bytes()[position] == best_option as u8 {
                break;
            }
        }
    }

    res
}

fn find_greatest_jump(remaining_chars: &str, position: usize) -> (char, String) {
    let options = "roygbv";
    let mut max_jump = 0;
    let mut best: char = '0';
    for option in options.chars() {
        let mut potential_position = position;
        let mut distance = 0;

        if !remaining_chars.contains(option) {
            continue;
        }

        loop {
            potential_position = (potential_position + 1) % options.len();
            distance += 1;

            if options.as_bytes()[potential_position] == option as u8 {
                break;
            }
        }

        if distance >= max_jump {
            max_jump = distance;
            best = option;
        }
    }

    (best, remaining_chars.replacen(best, "", 1))
}

fn main() {
    let input = include_str!("../puzzle");
    let answer = part1(input);
    dbg!(answer);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_correct() {
        let result = part1("rybryb");
        assert_eq!(result, 32);
    }
}
