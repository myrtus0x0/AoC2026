fn part1(src_info: &str) -> u32 {
    let mut res = 0;
    for line in src_info.lines().filter(|x| !x.is_empty()) {
        res += calc_cheapest_set(line);
    }

    res
}

fn calc_cheapest_set(line: &str) -> u32 {
    // position i of the ouput comes from instruction pos i mod k

    let barcode_len = line.len();

    // outer loop to determine the shortest length
    for i in 1..barcode_len + 1 {
        let mut set_pos: Vec<Option<char>> = vec![None; i];
        let is_valid = line
            .chars()
            .enumerate()
            .all(|(j, color)| match set_pos[j % i] {
                // if we have a blank, we can just set true
                _ if color == '?' => true,
                // we have no value yet, so we set it
                None => {
                    set_pos[j % i] = Some(color);
                    true
                }
                // if we have a value and it matches our already recorded one, then also good
                Some(existing) if existing == color => true,
                // if we already have value and not matching, then we need more instructions
                Some(_) => false,
            });

        if is_valid {
            let mut instruction_set = String::new();
            for c in set_pos {
                instruction_set.push(c.unwrap_or('r'));
            }
            println!(
                "shortest n instructions: ({}):{} -> {:?}",
                i, line, instruction_set
            );
            return i as u32;
        }
    }

    0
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
        let result = part1(
            "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
",
        );
        assert_eq!(result, 16);
    }
}
