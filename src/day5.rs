use std::collections::HashSet;
use std::fs;
use std::hash::Hash;
use std::io;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Op {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Op {
    fn apply_to(&self, val: u64) -> Option<u64> {
        match self {
            Op::Append(a) => {
                let digits: Vec<_> = val.to_string().chars().collect();
                let mut out_string = String::new();
                for d in digits {
                    out_string.push(d);
                }
                out_string += &format!("{a}");
                out_string.parse().ok()
            }
            Op::Mul(v) => Some(val * v),
            Op::Div(v) => Some(val / v),
            Op::Replace(a, b) => {
                let digits: Vec<_> = val
                    .to_string()
                    .chars()
                    .flat_map(|c| c.to_digit(10))
                    .map(u64::from)
                    .collect();
                let mut out_string = String::new();
                for d in digits {
                    if d == *a {
                        out_string += &format!("{b}");
                    } else {
                        out_string += &d.to_string();
                    }
                }
                out_string.parse().ok()
            }
            Op::Octal => format!("{val:o}").parse().ok(),
            Op::Backspace => {
                let digits: Vec<_> = val.to_string().chars().collect();
                let mut out_string = String::new();
                for &d in &digits[..digits.len() - 1] {
                    out_string.push(d);
                }
                out_string.parse().ok()
            }
        }
    }

    fn apply_to_capped(&self, val: u64) -> Option<u64> {
        let applied = self.apply_to(val)?;
        if applied.to_string().chars().count() > 4 {
            None
        } else {
            Some(applied)
        }
    }
}

impl FromStr for Op {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ if let Some((a, b)) = s.split_once("->").map(|(a, b)| (a.parse(), b.parse())) => {
                let (a, b) = (a?, b?);
                Self::Replace(a, b)
            }
            _ if let Some(v) = s.strip_prefix('/').map(|v| v.parse()) => Self::Div(v?),
            _ if let Some(v) = s.strip_prefix('*').map(|v| v.parse()) => Self::Mul(v?),
            _ => Self::Append(s.parse()?),
        })
    }
}

fn parse_ops(s: &str) -> Vec<Op> {
    let mut s_slice = s;
    let mut out = vec![];
    while !s_slice.is_empty() {
        let (Some(open), Some(close)) = (s_slice.find('['), s_slice.find(']')) else {
            break;
        };
        out.push((&s_slice[open + 1..close]).parse().unwrap());
        s_slice = &s_slice[close + 1..];
    }
    out
}

pub fn part_1() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day5.txt")?;
    let ops = parse_ops(&contents);
    let mut stack = vec![];
    for op in &ops {
        let Some(new_val) = op.apply_to(0) else {
            continue;
        };
        stack.push((new_val, op, 1));
    }
    let mut seen = HashSet::new();
    while let Some((val, _op, depth)) = stack.pop() {
        if depth == 3 {
            seen.insert(val);
            continue;
        }
        for op in &ops {
            let Some(new_val) = op.apply_to(val) else {
                continue;
            };
            stack.push((new_val, op, depth + 1));
        }
    }
    Ok(seen.iter().sum())
}

pub fn part_2() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day5.txt")?;
    let ops = parse_ops(&contents);
    let mut stack = vec![];
    for op in &ops {
        let Some(new_val) = op.apply_to_capped(0) else {
            continue;
        };
        stack.push((new_val, op, 1));
    }
    let mut seen = HashSet::new();
    while let Some((val, op, depth)) = stack.pop() {
        if !seen.insert((op, val)) {
            continue;
        }
        for op in &ops {
            let Some(new_val) = op.apply_to_capped(val) else {
                continue;
            };
            stack.push((new_val, op, depth + 1));
        }
    }
    let unqiue_nums: HashSet<_> = seen.into_iter().map(|(_, v)| v).collect();
    Ok(unqiue_nums.iter().sum())
}
