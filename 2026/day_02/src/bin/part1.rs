fn main() {
    let input = include_str!("../../input.txt");
    let result = part1(input);
    println!("{result}");
}

fn part1(input: &str) -> usize {
    const ORDER: &str = "roygbv";
    let mut color = 0;
    let mut group = 0;
    for c in input.trim().chars() {
        let instruction = ORDER.find(c).unwrap();
        if instruction <= color {
            group += 1;
        }
        color = instruction;
    }

    group * ORDER.len() + color
}

#[cfg(test)]
mod tests {
    use super::part1;

    #[test]
    fn test() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }
}
