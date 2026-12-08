fn part1(src_info: &str) -> u32 {
    let mut res: u32 = 0;
    let mut position = 0;
    let cycle = "roygbv";

    for instruction in src_info.chars() {
        loop {
            if !cycle.contains(instruction) {
                break;
            }

            position = (position + 1) % cycle.len();
            res += 1;

            if cycle.as_bytes()[position] == instruction as u8 {
                break;
            }
        }
    }

    res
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
        let result = part1("obbvb");
        assert_eq!(result, 16);
    }
}
