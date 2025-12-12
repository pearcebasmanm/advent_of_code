fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

fn part2(input: &str) -> u64 {
    input.split(",").map(invalid_ids).sum()
}

fn invalid_ids(line: &str) -> u64 {
    let (start_str, end_str) = line.split_once("-").unwrap();
    let start_num: u64 = start_str.parse().unwrap();
    let end_num: u64 = end_str.parse().unwrap();

    for num in start_num..=end_num {
        let str = num.to_string();
    }
    let even_length_start = start_str.len() % 2 == 0;
    let mut half = if even_length_start {
        start_str[..start_str.len() / 2].parse().unwrap()
    } else {
        10_u64.pow(start_str.len() as u32 / 2)
    };

    let double_num = |half| format!("{half}{half}").parse::<u64>().unwrap();

    while double_num(half) < start_num {
        half += 1;
    }

    let mut sum = 0;
    while double_num(half) <= end_num {
        sum += double_num(half);
        half += 1;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT: &str = "\
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
824824821-824824827,2121212118-2121212124";

    const MOCK_SOLUTION: u64 = 4174379265;

    #[test]
    fn test() {
        // part1(MOCK_INPUT);
        assert_eq!(part2(MOCK_INPUT), MOCK_SOLUTION);
    }
}
