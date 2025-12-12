fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> u32 {
    let mut count = 0;
    let mut dial = 50;
    for line in input.lines() {
        let (dir, clicks) = line.split_at(1);
        let clicks: u32 = clicks.parse().unwrap();
        count += match dir {
            "L" => (100 - dial + clicks) / 100 - (dial == 0) as u32,
            "R" => (dial + clicks) / 100,
            _ => unreachable!(),
        };
        dial = match dir {
            "L" => (dial + 100 - clicks % 100) % 100,
            "R" => (dial + clicks) % 100,
            _ => unreachable!(),
        };
    }
    count
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    const MOCK_SOLUTION: u32 = 6;

    #[test]
    fn test() {
        assert_eq!(part2(MOCK_INPUT), MOCK_SOLUTION);
    }

    #[test]
    fn custom() {
        assert_eq!(part2("R49\n"), 0);
        assert_eq!(part2("R50\n"), 1);
        assert_eq!(part2("L49\n"), 0);
        assert_eq!(part2("L50\n"), 1);
    }
}
