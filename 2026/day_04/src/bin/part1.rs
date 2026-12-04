fn main() {
    let input = include_str!("../../input.txt");
    let result = part1(input);
    println!("{result}");
}

fn part1(input: &str) -> usize {
    input.lines().map(min_seq_len).sum()
}

fn min_seq_len(line: &str) -> usize {
    'lengths: for length in 1.. {
        let mut instructions = vec![None; length];
        for (c, i) in line.bytes().zip((0..length).cycle()) {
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
    use super::part1;

    const MOCK_INPUT: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const MOCK_SOLUTION: usize = 16;

    #[test]
    fn test() {
        assert_eq!(part1(MOCK_INPUT), MOCK_SOLUTION);
    }
}
