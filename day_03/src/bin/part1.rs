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
        for tree in &self.tree_locations {
            let row = tree.0;
            let column = tree.1;

            for second_tree in &self.tree_locations {
                let height = row.abs_diff(second_tree.0);
                let width = column.abs_diff(second_tree.1);

                if height != width {
                    continue;
                }

                if second_tree.0 <= row || second_tree.1 <= column {
                    continue;
                }

                if self.map[row][column + width] && self.map[row + height][column] {
                    println!("square found!");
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
        assert_eq!(result, 5);
    }
}
