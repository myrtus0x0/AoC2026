use std::collections::HashMap;

const N_CANDIDATES: u32 = 3;

fn part1(src_info: &str) -> u32 {
    let mut res = 1;
    let mut ids = vec![];

    for line in src_info.lines() {
        ids.push(line.parse::<u32>().unwrap());
    }

    let mut map: HashMap<u32, u32> = HashMap::new();
    for x in ids {
        *map.entry(x).or_default() += 1;
    }

    let mut sorted: Vec<_> = map.iter().collect();

    sorted.sort_unstable_by_key(|&(_, &value)| std::cmp::Reverse(value));

    for x in sorted.iter().take(N_CANDIDATES as usize) {
        res *= x.0;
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
        let result = part1(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        );
        assert_eq!(result, 186276);
    }
}
