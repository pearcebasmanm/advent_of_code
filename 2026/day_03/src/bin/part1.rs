use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part1(input);
    println!("{result}");
}

fn part1(input: &str) -> u32 {
    let mut count = 0;
    let mut trees = HashSet::new();
    for (row, line) in input.trim().lines().enumerate() {
        let mut in_row = HashSet::new();
        for (col, cell) in line.chars().enumerate() {
            if cell == '#' {
                for &left_col in &in_row {
                    let dist = col - left_col;
                    if row >= dist
                        && trees.contains(&(row - dist, left_col))
                        && trees.contains(&(row - dist, col))
                    {
                        count += 1;
                    }
                }
                trees.insert((row, col));
                in_row.insert(col);
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::part1;

    const MOCK_INPUT_1: &str = "\
#...#
.....
.....
.....
#...#";

    const MOCK_INPUT_2: &str = "\
.#..#
.....
.....
.#..#
.....";

    const MOCK_INPUT_3: &str = "\
.....
.....
.##..
.##..
.....";

    const MOCK_INPUT_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const MOCK_INPUT_5: &str = "\
#..#
.##.
.##.
#..#";

    const MOCK_INPUT_6: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const MOCK_INPUT_7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const MOCK_INPUT_8: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const MOCK_INPUT_9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const MOCK_INPUT_10: &str = "\
#####
#####
#####
#####
#####";

    #[test]
    fn test_1() {
        assert_eq!(part1(MOCK_INPUT_1), 1);
        assert_eq!(part1(MOCK_INPUT_2), 1);
        assert_eq!(part1(MOCK_INPUT_3), 1);
        assert_eq!(part1(MOCK_INPUT_4), 1);
    }

    #[test]
    fn test_2() {
        assert_eq!(part1(MOCK_INPUT_5), 2);
        assert_eq!(part1(MOCK_INPUT_6), 2);
        assert_eq!(part1(MOCK_INPUT_7), 2);
        assert_eq!(part1(MOCK_INPUT_8), 2);
    }

    #[test]
    fn test_5() {
        assert_eq!(part1(MOCK_INPUT_9), 5);
    }

    #[test]
    fn test_30() {
        assert_eq!(part1(MOCK_INPUT_10), 30);
    }
}
