fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> usize {
    let input = input.replace("\n", "");
    'lengths: for length in 1.. {
        let mut instructions = vec![None; length];
        for (c, i) in input.bytes().zip((0..length).cycle()) {
            if c == b'?' {
                continue;
            }
            if let Some(color) = instructions[i]
                && color != c
            {
                continue 'lengths;
            }
            instructions[i] = Some(c);
        }
        return length;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    const MOCK_SOLUTION: usize = 16;

    #[test]
    fn test() {
        assert_eq!(part2(MOCK_INPUT), MOCK_SOLUTION);
    }
}
