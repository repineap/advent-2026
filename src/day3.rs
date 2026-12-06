use std::fs;
use std::io;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Spot {
    Tree,
    Ground,
}

impl From<char> for Spot {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TreeMap {
    width: usize,
    height: usize,
    map: Box<[Spot]>,
}

impl TreeMap {
    fn new(map: String) -> Self {
        let mut height = 0;
        let mut width = 0;
        let mut map_vec: Vec<Spot> = vec![];
        for map_line in map.lines() {
            width = map_line.len();
            for c in map_line.chars() {
                map_vec.push(c.into());
            }
            height += 1;
        }
        Self {
            width,
            height,
            map: map_vec.into_boxed_slice(),
        }
    }

    fn get_dim(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    fn get_spot(&self, row: usize, col: usize) -> Option<&Spot> {
        self.map.get(row * self.width + col)
    }

    fn get_checked_spot(&self, row: Option<usize>, col: Option<usize>) -> Option<&Spot> {
        let (row, col) = (row?, col?);
        self.get_spot(row, col)
    }

    fn is_square(&self, row: usize, col: usize, width: usize) -> bool {
        matches!(
            (
                self.get_spot(row, col),
                self.get_spot(row + width, col),
                self.get_spot(row, col + width),
                self.get_spot(row + width, col + width),
            ),
            (
                Some(Spot::Tree),
                Some(Spot::Tree),
                Some(Spot::Tree),
                Some(Spot::Tree)
            )
        )
    }

    fn num_unqiue_rotated_squares(&self, row: usize, col: usize) -> u64 {
        // who owns the diamond? width = 1 right shift = 3, down shift = 1
        // tl = row, col
        // tr = row + down_shift, col + right_shift
        // bl = row + right_shift, col - down_shift
        // br = row + right_shift + down_shift, col + right_shift - down_shift
        // right_shift = 1..self.width - col + 1
        // down_shift = 1..self.height - col + 1
        let mut count = 0;
        for right_shift in 1..self.width - col {
            for down_shift in 0..self.height - row {
                if let (Some(Spot::Tree), Some(Spot::Tree), Some(Spot::Tree), Some(Spot::Tree)) = (
                    self.get_spot(row, col),
                    self.get_spot(row + down_shift, col + right_shift),
                    self.get_checked_spot(
                        row.checked_add(right_shift),
                        col.checked_sub(down_shift),
                    ),
                    self.get_checked_spot(
                        row.checked_add(right_shift)
                            .and_then(|v| v.checked_add(down_shift)),
                        col.checked_add(right_shift)
                            .and_then(|v| v.checked_sub(down_shift)),
                    ),
                ) {
                    count += 1
                }
            }
        }
        count
    }
}

pub fn part_1() -> Result<u64, io::Error> {
    let input = fs::read_to_string("src/input/day3.txt")?;
    let tree_map = TreeMap::new(input);
    let (map_width, map_height) = tree_map.get_dim();
    let mut count = 0;
    for row in 0..map_height - 1 {
        for col in 0..map_width - 1 {
            for square_width in 1..map_width - col {
                if tree_map.is_square(row, col, square_width) {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

pub fn part_2() -> Result<u64, io::Error> {
    let input = fs::read_to_string("src/input/day3.txt")?;
    let tree_map = TreeMap::new(input);
    let (map_width, map_height) = tree_map.get_dim();
    let mut count = 0;
    for row in 0..map_height - 1 {
        for col in 0..map_width - 1 {
            count += tree_map.num_unqiue_rotated_squares(row, col);
        }
    }
    Ok(count)
}
