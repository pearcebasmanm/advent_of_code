use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input.txt");
    let result = part2(input);
    println!("{result}");
}

#[derive(Debug, Copy, Clone)]
enum Button<'a> {
    Octal,
    Backspace,
    Multiply(u32),
    Divide(u32),
    Replace(&'a str, &'a str),
    Append(u32),
}

fn part2(input: &str) -> u32 {
    let buttons: Vec<Button> = input
        .trim()
        .split(' ')
        .map(|button| parse(button.trim_matches(['[', ']'])))
        .collect();

    let mut reachable = HashSet::new();
    reachable.insert(0);
    let mut count = reachable.len();
    loop {
        reachable = apply_any(reachable, &buttons);
        if reachable.len() == count {
            break;
        }
        count = reachable.len();
    }

    reachable.into_iter().sum()
}

fn apply_any(reachable: HashSet<u32>, buttons: &[Button]) -> HashSet<u32> {
    let mut new = reachable.clone();

    for &button in buttons {
        for &num in &reachable {
            new.insert(apply(num, button));
        }
    }
    new
}

fn parse<'a>(label: &'a str) -> Button<'a> {
    match label {
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,
        _ if label.starts_with('*') => Button::Multiply(label[1..].parse().unwrap()),
        _ if label.starts_with('/') => Button::Divide(label[1..].parse().unwrap()),
        _ if let Some((x, y)) = label.split_once("->") => Button::Replace(x, y),
        _ => Button::Append(label.parse().unwrap()),
    }
}

fn apply(num: u32, button: Button) -> u32 {
    let res = match button {
        Button::Octal => format!("{num:o}").parse().unwrap(),
        Button::Backspace => num / 10,
        Button::Multiply(factor) => num * factor,
        Button::Divide(divisor) => num / divisor,
        Button::Replace(x, y) => num.to_string().replace(x, y).parse().unwrap(),
        Button::Append(digit) => num * 10 + digit,
    };
    if res > 9999 { num } else { res }
}

#[cfg(test)]
mod tests {
    use super::part2;

    const MOCK_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    const MOCK_SOLUTION: u32 = 35332647;

    #[test]
    fn test() {
        assert_eq!(part2(MOCK_INPUT), MOCK_SOLUTION);
    }
}
