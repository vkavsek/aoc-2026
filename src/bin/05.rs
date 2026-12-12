use std::str::FromStr;

use anyhow::anyhow;
use rapidhash::HashSetExt;
use rapidhash::fast::RapidHashSet;

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input
        .split('[')
        .skip(1)
        .map(|b| b.parse().unwrap())
        .collect();

    let mut reachable_displays = RapidHashSet::new();
    let mut display_after_one_press = Vec::new();
    let mut displays_after_two_presses = Vec::new();

    reachable_displays.insert(0);
    for a in buttons.iter() {
        let next_display = a.action(0);
        if reachable_displays.insert(next_display) {
            display_after_one_press.push(next_display);
        }
    }

    for &display in display_after_one_press.iter() {
        for b in buttons.iter() {
            let next_display = b.action(display);
            if reachable_displays.insert(next_display) {
                displays_after_two_presses.push(next_display);
            }
        }
    }

    for &display in displays_after_two_presses.iter() {
        for c in buttons.iter() {
            reachable_displays.insert(c.action(display));
        }
    }

    Some(reachable_displays.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input
        .split('[')
        .skip(1)
        .map(|b| b.parse().unwrap())
        .collect();

    let mut seen = [false; 10_000];
    let mut pending = Vec::new();

    seen[0] = true;
    pending.push(0);
    let mut total = 0;

    while let Some(display) = pending.pop() {
        for button in buttons.iter() {
            if let Some(modified_display) = button.action_verify(display)
                && !seen[modified_display as usize]
            {
                pending.push(modified_display);
                seen[modified_display as usize] = true;
                total += modified_display;
            }
        }
    }

    Some(total)
}

#[derive(Debug)]
enum Button {
    Num(u64),
    Mult(u64),
    Div(u64),
    Repl { from: u64, to: u64 },
    Oct,
    Bksp,
}

impl Button {
    fn action(&self, display: u64) -> u64 {
        match self {
            Button::Num(d) => display * 10 + *d,
            Button::Mult(d) => display * *d,
            Button::Div(d) => display / *d,
            Button::Oct => octal(display).expect("invalid octal conversion"),
            Button::Bksp => display / 10,
            Button::Repl { from, to } => repl(display, *from, *to).expect("invalid repl"),
        }
    }

    fn action_verify(&self, display: u64) -> Option<u64> {
        let n = self.action(display);
        if n > 9999 { None } else { Some(n) }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().trim_matches(|c| c == '[' || c == ']').as_bytes();
        let get_c = |n| s.get(n).copied().ok_or_else(|| anyhow!("Empty button"));
        let get_number = || {
            s[1..]
                .iter()
                .map(|d| (*d - b'0') as u64)
                .reduce(|acc, d| acc * 10 + d)
                .ok_or(anyhow!("invalid mult command"))
        };

        match get_c(0)? {
            b'o' => Ok(Button::Oct),
            b'b' => Ok(Button::Bksp),
            b'*' => Ok(Button::Mult(get_number()?)),
            b'/' => Ok(Button::Div(get_number()?)),
            d if d.is_ascii_digit() => {
                if s.len() == 1 {
                    Ok(Button::Num((d - b'0') as u64))
                } else {
                    Ok(Button::Repl {
                        from: (d - b'0') as u64,
                        to: (get_c(3)? - b'0') as u64,
                    })
                }
            }
            _ => Err(anyhow!("Invalid button")),
        }
    }
}

fn octal(n: u64) -> Option<u64> {
    if n < 8 {
        return Some(n);
    }

    octal(n / 8)?.checked_mul(10)?.checked_add(n % 8)
}

fn repl(n: u64, from: u64, to: u64) -> Option<u64> {
    let d = n % 10;
    let out_d = if d == from { to } else { d };
    if n < 10 {
        return Some(out_d);
    }

    repl(n / 10, from, to)?.checked_mul(10)?.checked_add(out_d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_digit_multiplication_and_division() {
        let multiply = "[*11]".parse::<Button>().unwrap();
        let divide = "[/11]".parse::<Button>().unwrap();

        assert_eq!((multiply.action(22), divide.action(22)), (242, 2));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
