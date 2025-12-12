fn main() {
    let input = include_str!("../../input.txt");
    let result = part1(input);
    println!("{result}");
}

fn part1(input: &str) -> u32 {
    let mut count = 0;
    let mut dial = 50;
    for line in input.lines() {
        let (dir, clicks) = line.split_at(1);
        let clicks: u32 = clicks.parse().unwrap();
        dial = match dir {
            "L" => (dial + 100 - clicks % 100) % 100,
            "R" => (dial + clicks) % 100,
            _ => unreachable!(),
        };
        if dial == 0 {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::part1;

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

    const MOCK_SOLUTION: u32 = 3;

    #[test]
    fn test() {
        assert_eq!(part1(MOCK_INPUT), MOCK_SOLUTION);
    }
}
