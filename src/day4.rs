use std::cmp::Reverse;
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
    Blank,
}

/*
 * 3 chars: rgr, best solution is rg which will print rgr
 * [
 *  [None],
 *  [None, None],
 *  [None, None, None]]
 * ]
 * r (0)
 * [r], [r, None], [r, None, None]
 * g (1)
 * None, [r, g], [r, g, None]
 * r (2)
 * None, [r, g], [r, g, r]
 */

fn solve_line(line: &str) -> u64 {
    let mut solution = vec![];
    let num_spots = line.len();
    let mut possibilities: Vec<_> = (1..=num_spots).collect();
    for n in 1..=num_spots {
        let n_vec: Vec<Option<char>> = vec![None; n];
        solution.push(Some(n_vec));
    }
    for (char_idx, color) in line.char_indices() {
        if color == '?' {
            continue;
        }
        for spot in 0..num_spots {
            if let Some(Some(solution_spot)) = solution.get_mut(spot)
                && let Some(entry) = solution_spot.get_mut(char_idx % (spot + 1))
            {
                if let Some(color_entry) = entry
                    && *color_entry != color
                    && let Some(possibilties_entry) = possibilities.get_mut(spot)
                {
                    // invalid length
                    *possibilties_entry = 0;
                } else {
                    *entry = Some(color);
                }
            }
        }
    }
    for v in possibilities {
        if v != 0 {
            return v as u64;
        }
    }
    0
}

pub fn part_1() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day4.txt")?;
    let mut sum = 0;
    for line in contents.lines() {
        sum += solve_line(line);
    }
    Ok(sum)
}

pub fn part_2() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day4.txt")?;
    let mut sum = 0;
    let mut full_barcode = String::with_capacity(contents.len());
    for line in contents.lines() {
        full_barcode += line;
    }
    sum += solve_line(&full_barcode);
    Ok(sum)
}
