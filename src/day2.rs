use std::collections::HashMap;
use std::fs;
use std::io;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<&Color> for i64 {
    fn from(value: &Color) -> Self {
        match &value {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Ok(match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => return Err(format!("{c} is not a valid color")),
        })
    }
}

impl Color {
    fn next(&self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }

    fn last(&self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Violet => Self::Blue,
            Self::Blue => Self::Green,
            Self::Green => Self::Yellow,
            Self::Yellow => Self::Orange,
            Self::Orange => Self::Red,
        }
    }

    fn to_next(self) -> Self {
        self.next()
    }

    fn color_dist(&self, other: &Self) -> u64 {
        let other_color_idx: i64 = other.into();
        let self_color_idx: i64 = self.into();
        if self_color_idx == other_color_idx {
            6
        } else if other_color_idx > self_color_idx {
            (other_color_idx - self_color_idx).unsigned_abs()
        } else {
            (6 - (self_color_idx - other_color_idx)).unsigned_abs()
        }
    }
}

pub fn part_1() -> Result<u64, io::Error> {
    let input = fs::read_to_string("src/input/day2.txt")?;
    let mut current_color = Color::Red;
    let mut count = 0;
    for next_color in input.chars().flat_map(Color::try_from) {
        current_color.to_next();
        count += 1;
        while current_color != next_color {
            current_color = current_color.to_next();
            count += 1;
        }
    }
    Ok(count)
}

pub fn part_2() -> Result<u64, io::Error> {
    let input = fs::read_to_string("src/input/day2.txt")?;

    let mut colors_remaining: HashMap<Color, u64> =
        input
            .chars()
            .flat_map(Color::try_from)
            .fold(HashMap::new(), |mut map, color| {
                *map.entry(color).or_default() += 1;
                map
            });

    let mut current_color = Color::Red;
    let mut count = 0;
    loop {
        let mut best_color = current_color;
        for _ in 0..6 {
            if let Some(remaining) = colors_remaining.get_mut(&best_color)
                && *remaining > 0
            {
                *remaining -= 1;
                count += current_color.color_dist(&best_color);
                break;
            } else {
                colors_remaining.remove(&best_color);
            }
            best_color = best_color.last();
        }
        if colors_remaining.is_empty() {
            break;
        }
        current_color = best_color;
    }

    Ok(count)
}
