use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::str::FromStr;

struct LightGrid {
    lights: HashMap<u64, Vec<u64>>,
    num_lights: usize,
}

impl FromStr for LightGrid {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lights: HashMap<u64, Vec<u64>> = HashMap::new();
        for line in s.lines() {
            let (from, to) = line.split_once('-').unwrap();
            let from = from.parse()?;
            let from_entry = lights.entry(from).or_default();
            for to_light in to.split(',') {
                let to_light = to_light.parse()?;
                from_entry.push(to_light);
            }
        }
        let forward_pass: Vec<_> = lights
            .iter()
            .map(|(k, values)| (*k, values.clone()))
            .collect();
        let mut num_lights = forward_pass.len();
        for (k, values) in forward_pass {
            for value in values {
                lights
                    .entry(value)
                    .or_insert_with(|| {
                        num_lights += 1;
                        vec![]
                    })
                    .push(k);
            }
        }
        Ok(LightGrid { lights, num_lights })
    }
}

pub fn part_1() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day6.txt")?;
    let light_grid: LightGrid = contents.parse().unwrap();
    let mut stack: VecDeque<_> = light_grid
        .lights
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .collect();
    debug_assert_eq!(stack.len(), 4);
    let mut seen: HashSet<&u64> = stack.iter().map(|(k, _)| *k).collect();
    while stack.len() > 1 {
        let Some((_, front_neighbors)) = stack.pop_front() else {
            panic!("How'd you get here?")
        };
        for neighbor in front_neighbors {
            if !seen.insert(neighbor) {
                continue;
            }
            if let Some(neighbor_entry) = light_grid.lights.get(neighbor) {
                stack.push_back((neighbor, neighbor_entry));
            }
        }
    }
    Ok(*stack.pop_front().unwrap().0)
}

pub fn part_2() -> Result<String, io::Error> {
    let contents = fs::read_to_string("src/input/day6.txt")?;
    let light_grid: LightGrid = contents.parse().unwrap();
    let dim = light_grid.num_lights.isqrt();
    let mut final_grid = vec![vec![0; dim]; dim];
    let (corner_id, corner_neighbors) = light_grid
        .lights
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .nth(1)
        .expect("Must have 1");
    let right_light = corner_neighbors[0];
    let down_light = corner_neighbors[1];
    final_grid[0][0] = *corner_id;
    let mut seen = HashSet::from([*corner_id, down_light]);
    let mut top_stack = VecDeque::from([(right_light, 1, 0)]);
    let mut stack = VecDeque::from([(down_light, 0, 1)]);
    while let Some((light_id, x, y)) = top_stack.pop_front() {
        seen.insert(light_id);
        final_grid[y][x] = light_id;
        if let Some(light_entry) = light_grid.lights.get(&light_id) {
            match light_entry.len() {
                2 => {
                    // top right corner
                    for neighbor in light_entry {
                        if seen.insert(*neighbor) {
                            stack.push_back((*neighbor, x, y + 1));
                        }
                    }
                }
                3 => {
                    // top side
                    for neighbor in light_entry {
                        if !seen.insert(*neighbor) {
                            continue;
                        }
                        if let Some(neighbor_entry) = light_grid.lights.get(neighbor) {
                            match neighbor_entry.len() {
                                2 | 3 => {
                                    top_stack.push_back((*neighbor, x + 1, y));
                                }
                                _ => {
                                    stack.push_back((*neighbor, x, y + 1));
                                }
                            };
                        }
                    }
                }
                _ => unreachable!("Iterating the top line"),
            }
        }
    }

    while let Some((top_stack, x, y)) = stack.pop_front() {
        final_grid[y][x] = top_stack;
        if let Some(neighbors) = light_grid.lights.get(&top_stack) {
            for neighbor in neighbors {
                if !seen.insert(*neighbor) {
                    continue;
                }
                stack.push_back((*neighbor, x, y + 1));
            }
        }
    }

    let mut one_x = 0;
    let mut one_y = 0;

    for i in 0..dim {
        for j in 0..dim {
            if final_grid[j][i] == 1 {
                one_x = i;
                one_y = j;
            }
        }
    }

    // at this point final grid is a flipped grid so we need to right it
    // using the number of steps and direction from 1 -> 2 + 1 -> target we should be able to figure out it out right?
    let mut stack = VecDeque::from([(1, (one_x, one_y), (0i64, 0i64))]);
    let mut visited = HashSet::new();
    let mut two_diff = (0, 0);
    let mut seven_diff = (0, 0);
    while let Some((light_id, (top_stack_x, top_stack_y), (x_depth, y_depth))) = stack.pop_front() {
        if light_id == 2 {
            two_diff = (x_depth, y_depth);
        }

        if light_id == 2026 {
            seven_diff = (x_depth, y_depth);
        }

        if let Some(x_left) = top_stack_x.checked_sub(1)
            && let Some(left) = final_grid.get(top_stack_y).and_then(|e| e.get(x_left))
            && visited.insert(left)
        {
            stack.push_back((*left, (x_left, top_stack_y), (x_depth - 1, y_depth)));
        }

        if let Some(left) = final_grid
            .get(top_stack_y)
            .and_then(|e| e.get(top_stack_x + 1))
            && visited.insert(left)
        {
            stack.push_back((
                *left,
                (top_stack_x + 1, top_stack_y),
                (x_depth + 1, y_depth),
            ));
        }

        if let Some(y_left) = top_stack_y.checked_sub(1)
            && let Some(left) = final_grid.get(y_left).and_then(|e| e.get(top_stack_x))
            && visited.insert(left)
        {
            stack.push_back((*left, (top_stack_x, y_left), (x_depth, y_depth - 1)));
        }

        if let Some(left) = final_grid
            .get(top_stack_y + 1)
            .and_then(|e| e.get(top_stack_x))
            && visited.insert(left)
        {
            stack.push_back((
                *left,
                (top_stack_x, top_stack_y + 1),
                (x_depth, y_depth + 1),
            ));
        }
    }

    let one_two_displacement = (-18f64, 29f64);

    let one_real_pos = (47, 30);

    let real_dist = (one_two_displacement.0.powi(2) + one_two_displacement.1.powi(2)).sqrt();

    let my_dist = (two_diff.0.pow(2) as f64 + two_diff.1.pow(2) as f64).sqrt();

    let ratio = (real_dist / my_dist) as i64;

    let solution = (
        seven_diff.0 * ratio + one_real_pos.0,
        seven_diff.1 * ratio + one_real_pos.1,
    );

    //     println!("Solution: {solution:?}");
    //
    //     println!("{}", (two_diff.0.abs() + two_diff.1.abs()) as f64 / 47f64);
    //
    //     println!(
    //         "{:?} | {two_pos:?} | {two_diff:?} | {seven_pos:?} | {seven_diff:?}",
    //         (one_x, one_y)
    //     );

    // 42,55 came from (27, 4) | (9, 33) | (-18, 29) | (22, 29) | (-5, 25)
    // ^ this is probably the real orientation and just got lucky
    // this really is sucky and I want to revisit after this is done

    Ok(format!("{},{}", solution.0, solution.1))
}
