fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> usize {
    let input = input.trim();
    const PENALTY: &str = "rvbgyo";
    let penalty = input
        .chars()
        .map(|c| PENALTY.find(c).unwrap())
        .max()
        .unwrap();
    input.len() * 6 - penalty
}

#[cfg(test)]
mod tests {
    use super::part2;

    #[test]
    fn test() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
