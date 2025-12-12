use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> u32 {
    let mut frequencies = HashMap::new();
    for line in input.lines() {
        let id = line.parse().unwrap();
        *frequencies.entry(id).or_default() += 1;
    }
    let mut freq_iter = frequencies.into_iter().map(|(id, count)| (count, id));
    let mut smallest: [(u32, u32); 3] = (&mut freq_iter)
        .take(3)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    for (count, id) in freq_iter {
        smallest.sort();
        if smallest[2].0 > count {
            smallest[2] = (count, id);
        }
    }

    smallest.iter().map(|(_, id)| id).product()
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    const MOCK_SOLUTION: u32 = 193050;

    #[test]
    fn test() {
        assert_eq!(part2(MOCK_INPUT), MOCK_SOLUTION);
    }
}
