#[derive(Debug)]
struct TreeMap {
    map: Vec<Vec<bool>>,
    tree_locations: Vec<(usize, usize)>,
    n_squares: usize,
}

impl TreeMap {
    fn new(raw_map: &str) -> Self {
        let mut map: Vec<Vec<bool>> = vec![];
        let mut tree_locations: Vec<(usize, usize)> = vec![];
        for (r, row_str) in raw_map.lines().enumerate() {
            let mut row = vec![];
            for c in row_str.char_indices() {
                if c.1 == '#' {
                    row.push(true);
                    tree_locations.push((r, c.0));
                } else {
                    row.push(false);
                }
            }

            map.push(row);
        }
        Self {
            map,
            tree_locations,
            n_squares: 0,
        }
    }

    fn calculate_squares(&mut self) {
        self.n_squares = 0;

        for (index, &(row, column)) in self.tree_locations.iter().enumerate() {
            let first = (row as isize, column as isize);

            for &(other_row, other_column) in &self.tree_locations[index + 1..] {
                let second = (other_row as isize, other_column as isize);
                let row_sum = first.0 + second.0;
                let column_sum = first.1 + second.1;
                let row_d = second.0 - first.0;
                let column_d = second.1 - first.1;

                let corner_1 = (row_sum - column_d, column_sum + row_d);
                let corner_2 = (row_sum + column_d, column_sum - row_d);
                if corner_1.0 % 2 != 0 || corner_1.1 % 2 != 0 {
                    continue;
                }

                let corner_1 = (corner_1.0 / 2, corner_1.1 / 2);
                let corner_2 = (corner_2.0 / 2, corner_2.1 / 2);

                if corner_1 < first || corner_2 < first {
                    continue;
                }

                if [corner_1, corner_2].into_iter().all(|(r, c)| {
                    r >= 0
                        && c >= 0
                        && self
                            .map
                            .get(r as usize)
                            .and_then(|row| row.get(c as usize))
                            .copied()
                            .unwrap_or(false)
                }) {
                    self.n_squares += 1;
                }
            }
        }
    }
}

fn part1(src_info: &str) -> u32 {
    let mut parsed_map = TreeMap::new(src_info);
    parsed_map.calculate_squares();

    parsed_map.n_squares as u32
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
            "#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(result, 6);
    }
}
