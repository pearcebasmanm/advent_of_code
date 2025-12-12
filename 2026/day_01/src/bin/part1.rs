use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part1(input);
    println!("{result}");
}

fn part1(input: &str) -> u32 {
    let mut frequencies = HashMap::new();
    for line in input.lines() {
        let id = line.parse().unwrap();
        *frequencies.entry(id).or_default() += 1;
    }
    let mut freq_iter = frequencies.into_iter().map(|(id, count)| (count, id));
    let mut largest: [(u32, u32); 3] = (&mut freq_iter)
        .take(3)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    for (count, id) in freq_iter {
        largest.sort();
        if largest[0].0 < count {
            largest[0] = (count, id);
        }
    }

    largest.iter().map(|(_, id)| id).product()
}

#[cfg(test)]
mod tests {
    use super::part1;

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

    const MOCK_SOLUTION: u32 = 186276;

    #[test]
    fn test() {
        assert_eq!(part1(MOCK_INPUT), MOCK_SOLUTION);
    }
}
