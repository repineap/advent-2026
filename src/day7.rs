use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Instruction {
    Position(i64, i64),
    Translation(i64, i64, String),
    Between(String, String),
    Opposite(String, String),
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(other_part: &str) -> Result<Self, Self::Err> {
        if let Some((x_part, y_part)) = other_part.split_once(',')
            && let Ok(x) = x_part.parse()
            && let Ok(y) = y_part.parse()
        {
            Ok(Self::Position(x, y))
        } else if let Some((first_symbol, second_symbol)) = other_part.split_once(" and ") {
            Ok(Self::Between(
                String::from(first_symbol),
                String::from(second_symbol),
            ))
        } else if let Some((translation_part, other_symbol)) = other_part.split_once(" from ")
            && let Some((x_part, y_part)) = translation_part.split_once(',')
            && let Ok(x) = x_part.parse()
            && let Ok(y) = y_part.parse()
        {
            Ok(Self::Translation(x, y, String::from(other_symbol)))
        } else {
            Err(String::from("Something went wrong"))
        }
    }
}

fn get_multi_instruction_map(input: &str) -> Result<HashMap<String, Vec<Instruction>>, String> {
    let mut out: HashMap<String, Vec<Instruction>> = HashMap::new();
    for line in input.lines() {
        if let Some((target_symbol, other_part)) = line.split_once(" is at ") {
            // A is at X,Y
            out.entry(String::from(target_symbol))
                .or_default()
                .push(other_part.parse()?);
        } else if let Some((target_symbol, other_part)) = line.split_once(" is between ") {
            let other_parsed: Instruction = other_part.parse()?;
            // A is between B and C
            out.entry(String::from(target_symbol))
                .or_default()
                .push(other_parsed.clone());
            if let Instruction::Between(first_symbol, second_symbol) = other_parsed {
                // B is opposite A to C
                out.entry(first_symbol.clone())
                    .or_default()
                    .push(Instruction::Opposite(
                        String::from(target_symbol),
                        second_symbol.clone(),
                    ));
                // C is opposite A to B
                out.entry(second_symbol)
                    .or_default()
                    .push(Instruction::Opposite(
                        String::from(target_symbol),
                        first_symbol,
                    ));
            }
        } else if let Some((target_symbol, other_part)) = line.split_once(" is ") {
            // A is X,Y FROM B
            let other_parsed: Instruction = other_part.parse()?;
            out.entry(String::from(target_symbol))
                .or_default()
                .push(other_parsed.clone());
            if let Instruction::Translation(x_dist, y_dist, other_symbol) = other_parsed {
                // B is -X,-Y from A
                out.entry(other_symbol)
                    .or_default()
                    .push(Instruction::Translation(
                        -x_dist,
                        -y_dist,
                        String::from(target_symbol),
                    ));
            }
        }
    }
    for list in out.values_mut() {
        list.sort();
    }
    Ok(out)
}

fn located_cached(
    target: &str,
    inst_map: &HashMap<String, Vec<Instruction>>,
    location_cache: &mut HashMap<String, (i64, i64)>,
    seen: &mut HashSet<(String, Instruction)>,
) -> Option<(i64, i64)> {
    let instructions = inst_map.get(target).expect("MISSING PARSE");
    if let Some(target_location) = location_cache.get(target) {
        return Some(*target_location);
    }
    for inst in instructions {
        if !seen.insert((target.to_owned(), inst.clone())) {
            continue;
        }
        match inst {
            Instruction::Position(x, y) => {
                println!("Found position {x} {y} for {target}");
                return Some((*x, *y));
            }
            Instruction::Translation(x_dist, y_dist, translation_symbol) => {
                if let Some((translation_x, translation_y)) =
                    located_cached(translation_symbol, inst_map, location_cache, seen)
                {
                    return Some((translation_x + x_dist, translation_y + y_dist));
                }
            }
            Instruction::Between(first_symbol, second_symbol) => {
                let Some((first_x, first_y)) =
                    located_cached(first_symbol, inst_map, location_cache, seen)
                else {
                    continue;
                };
                location_cache.insert(first_symbol.clone(), (first_x, first_y));
                let Some((second_x, second_y)) =
                    located_cached(second_symbol, inst_map, location_cache, seen)
                else {
                    continue;
                };
                location_cache.insert(second_symbol.clone(), (first_x, first_y));
                return Some(((second_x + first_x) / 2, (second_y + first_y) / 2));
            }
            Instruction::Opposite(first_symbol, second_symbol) => {
                let Some((first_x, first_y)) =
                    located_cached(first_symbol, inst_map, location_cache, seen)
                else {
                    continue;
                };
                location_cache.insert(first_symbol.clone(), (first_x, first_y));
                let Some((second_x, second_y)) =
                    located_cached(second_symbol, inst_map, location_cache, seen)
                else {
                    continue;
                };
                location_cache.insert(second_symbol.clone(), (first_x, first_y));
                return Some((2 * first_x - second_x, 2 * first_y - second_y));
            }
        }
    }
    None
}

pub fn part_1() -> Result<String, String> {
    let contents =
        fs::read_to_string("src/input/day7.txt").map_err(|_| String::from("File load error"))?;
    let instruction_map: HashMap<_, _> = get_multi_instruction_map(&contents)?;
    let mut cache = HashMap::new();
    let mut seen = HashSet::new();
    let shovel_location = located_cached("SHOVEL", &instruction_map, &mut cache, &mut seen)
        .ok_or_else(|| String::from("No SHOVEL location found"))?;
    Ok(format!("{},{}", shovel_location.0, shovel_location.1))
}

pub fn part_2() -> Result<String, String> {
    let contents =
        fs::read_to_string("src/input/day7.txt").map_err(|_| String::from("File load error"))?;
    let instruction_map: HashMap<_, _> = get_multi_instruction_map(&contents)?;
    let mut cache = HashMap::new();
    let mut seen = HashSet::new();
    let x_location = located_cached("X", &instruction_map, &mut cache, &mut seen)
        .ok_or_else(|| String::from("No X location found"))?;
    Ok(format!("{},{}", x_location.0, x_location.1))
}
