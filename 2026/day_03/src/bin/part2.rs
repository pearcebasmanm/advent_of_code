use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> u32 {
    let mut count = 0;
    let mut trees = HashSet::new();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, cell) in line.chars().enumerate() {
            if cell == '#' {
                for (r, c) in trees.iter().filter(|&&(_, c)| c < col) {
                    let dr = row - r;
                    let dc = col - c;
                    if row >= dr + dc
                        && line.len() >= col + dr
                        && trees.contains(&(row - dr - dc, col - dc + dr))
                        && trees.contains(&(row - dc, col + dr))
                    {
                        count += 1;
                    }
                }
                trees.insert((row, col));
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT_1: &str = "\
#...#
.....
.....
.....
#...#";

    const MOCK_INPUT_2: &str = "\
.#...
....#
.....
#....
...#.";

    const MOCK_INPUT_3: &str = "\
..#..
.....
#...#
.....
..#..";

    const MOCK_INPUT_4: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

    const MOCK_INPUT_5: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const MOCK_INPUT_6: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const MOCK_INPUT_7: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const MOCK_INPUT_8: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_1() {
        assert_eq!(part2(MOCK_INPUT_1), 1);
        assert_eq!(part2(MOCK_INPUT_2), 1);
        assert_eq!(part2(MOCK_INPUT_3), 1);
        assert_eq!(part2(MOCK_INPUT_4), 1);
    }

    #[test]
    fn test_6() {
        assert_eq!(part2(MOCK_INPUT_5), 6);
        assert_eq!(part2(MOCK_INPUT_6), 6);
    }

    #[test]
    fn test_5() {
        assert_eq!(part2(MOCK_INPUT_7), 5);
    }

    #[test]
    fn test_196() {
        assert_eq!(part2(MOCK_INPUT_8), 196);
    }
}
