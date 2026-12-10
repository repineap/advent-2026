use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Instruction {
    Position(i64, i64),
    Translation(i64, i64, Box<Instruction>),
    Between(Box<Instruction>, Box<Instruction>),
    Opposite(Box<Instruction>, Box<Instruction>),
    Symbol(Box<str>),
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
                Box::new(Self::Symbol(Box::from(first_symbol))),
                Box::new(Self::Symbol(Box::from(second_symbol))),
            ))
        } else if let Some((translation_part, other_symbol)) = other_part.split_once(" from ")
            && let Some((x_part, y_part)) = translation_part.split_once(',')
            && let Ok(x) = x_part.parse()
            && let Ok(y) = y_part.parse()
        {
            Ok(Self::Translation(
                x,
                y,
                Box::new(Self::Symbol(Box::from(other_symbol))),
            ))
        } else {
            Err(String::from("Something went wrong"))
        }
    }
}

fn get_multi_instruction_map(
    input: &str,
) -> Result<HashMap<Instruction, Vec<Instruction>>, String> {
    let mut out: HashMap<Instruction, Vec<Instruction>> = HashMap::new();
    for line in input.lines() {
        if let Some((target_symbol, other_part)) = line.split_once(" is at ") {
            // A is at X,Y
            out.entry(Instruction::Symbol(Box::from(target_symbol)))
                .or_default()
                .push(other_part.parse()?);
        } else if let Some((target_symbol, other_part)) = line.split_once(" is between ") {
            let other_parsed: Instruction = other_part.parse()?;
            // A is between B and C
            out.entry(Instruction::Symbol(Box::from(target_symbol)))
                .or_default()
                .push(other_parsed.clone());
            if let Instruction::Between(first_symbol, second_symbol) = other_parsed {
                // B is opposite A to C
                out.entry(*first_symbol.clone())
                    .or_default()
                    .push(Instruction::Opposite(
                        Box::new(Instruction::Symbol(Box::from(target_symbol))),
                        second_symbol.clone(),
                    ));
                // C is opposite A to B
                out.entry(*second_symbol)
                    .or_default()
                    .push(Instruction::Opposite(
                        Box::new(Instruction::Symbol(Box::from(target_symbol))),
                        first_symbol,
                    ));
            }
        } else if let Some((target_symbol, other_part)) = line.split_once(" is ") {
            // A is X,Y FROM B
            let other_parsed: Instruction = other_part.parse()?;
            out.entry(Instruction::Symbol(Box::from(target_symbol)))
                .or_default()
                .push(other_parsed.clone());
            if let Instruction::Translation(x_dist, y_dist, other_symbol) = other_parsed {
                // B is -X,-Y from A
                out.entry(*other_symbol)
                    .or_default()
                    .push(Instruction::Translation(
                        -x_dist,
                        -y_dist,
                        Box::new(Instruction::Symbol(Box::from(target_symbol))),
                    ));
            }
        }
    }
    for list in out.values_mut() {
        list.sort();
    }
    Ok(out)
}

/* Instruction::Position(x, y) => {
    location_cache.insert(target.to_owned(), (*x, *y));
    out.push(Instruction::Position(*x, *y));
}
Instruction::Translation(x_dist, y_dist, translation_symbol) => {
    for expanded_instruction in located_cached(
        *translation_symbol.clone(),
        inst_map,
        location_cache,
        seen,
        depth + 1,
    ) {
        match expanded_instruction {
            Instruction::Position(_, _) => todo!(),
            Instruction::Translation(_, _, instruction) => todo!(),
            Instruction::Between(instruction, instruction1) => todo!(),
            Instruction::Opposite(instruction, instruction1) => todo!(),
            Instruction::Symbol(_) => todo!(),
        }
        out.push(Instruction::Position(
            translation_x + x_dist,
            translation_y + y_dist,
        ));
    }
}
Instruction::Between(first_symbol, second_symbol) => {
    let Some((first_x, first_y)) =
        located_cached(first_symbol, inst_map, location_cache, seen, depth + 1)
    else {
        continue;
    };
    location_cache.insert(first_symbol.clone(), (first_x, first_y));
    let Some((second_x, second_y)) =
        located_cached(second_symbol, inst_map, location_cache, seen, depth + 1)
    else {
        continue;
    };
    location_cache.insert(second_symbol.clone(), (first_x, first_y));
    out.push(Instruction::Position(
        (second_x + first_x) / 2,
        (second_y + first_y) / 2,
    ));
}
Instruction::Opposite(first_symbol, second_symbol) => {
    let Some((first_x, first_y)) =
        located_cached(first_symbol, inst_map, location_cache, seen, depth + 1)
    else {
        continue;
    };
    location_cache.insert(first_symbol.clone(), (first_x, first_y));
    let Some((second_x, second_y)) =
        located_cached(second_symbol, inst_map, location_cache, seen, depth + 1)
    else {
        continue;
    };
    location_cache.insert(second_symbol.clone(), (first_x, first_y));
    out.push(Instruction::Position(
        2 * first_x - second_x,
        2 * first_y - second_y,
    ));
}
Instruction::Symbol(_) => return Some(inst),
*/

fn located_cached(
    target: Instruction,
    inst_map: &HashMap<Instruction, Vec<Instruction>>,
    location_cache: &mut HashMap<Instruction, (i64, i64)>,
    seen: &mut HashSet<(Instruction, Instruction)>,
    depth: usize,
) -> Vec<Instruction> {
    match target {
        Instruction::Position(x, y) => return vec![Instruction::Position(x, y)],
        Instruction::Translation(x_disp, y_disp, other_instruction) => match *other_instruction {
            Instruction::Position(other_x, other_y) => {
                vec![Instruction::Position(other_x + x_disp, other_y + y_disp)]
            }
            _ => panic!("TRANSLATION: {other_instruction:?}",),
        },
        Instruction::Between(left_instruction, right_instruction) => {
            match (*left_instruction.clone(), *right_instruction.clone()) {
                (
                    Instruction::Position(left_x, left_y),
                    Instruction::Position(right_x, right_y),
                ) => vec![Instruction::Position(
                    (left_x + right_x) / 2,
                    (left_y + right_y) / 2,
                )],
                _ => panic!("BETWEEN: {left_instruction:?} {right_instruction:?}"),
            }
        }
        Instruction::Opposite(mid_instruction, opposite_instruction) => {
            match (*mid_instruction.clone(), *opposite_instruction.clone()) {
                (
                    Instruction::Position(mid_x, mid_y),
                    Instruction::Position(opposite_x, opposite_y),
                ) => vec![Instruction::Position(
                    2 * mid_x - opposite_x,
                    2 * mid_y - opposite_y,
                )],
                _ => panic!("OPPOSITE: {mid_instruction:?} {opposite_instruction:?}"),
            }
        }
        Instruction::Symbol(_) => inst_map[&target]
            .clone()
            .into_iter()
            .flat_map(|inst| located_cached(inst, inst_map, location_cache, seen, depth + 1))
            .collect(),
    }
    // let instructions = &inst_map[&target];
    // if let Some(target_location) = location_cache.get(&target) {
    //     return vec![Instruction::Position(target_location.0, target_location.1)];
    // }
    // let mut out = vec![];
    // println!("{instructions:?}");
    // for inst in instructions {
    //     if !seen.insert((target.clone(), inst.clone())) {
    //         continue;
    //     }
    //     match inst {
    //         Instruction::Position(x, y) => out.push(Instruction::Position(*x, *y)),
    //         Instruction::Translation(x_dist, y_dist, instruction) => {
    //             for expanded_inst in located_cached(
    //                 *instruction.clone(),
    //                 inst_map,
    //                 location_cache,
    //                 seen,
    //                 depth + 1,
    //             ) {
    //                 println!("TRANSLATION: {expanded_inst:?}");
    //                 match expanded_inst {
    //                     Instruction::Position(x, y) => {
    //                         location_cache.insert(target.clone(), (x + x_dist, y + y_dist));
    //                         out.push(Instruction::Position(x + x_dist, y + y_dist))
    //                     }
    //                     _ => panic!("Translation: {expanded_inst:?}"), // Instruction::Translation(_, _, instruction) => todo!(),
    //                                                                    // Instruction::Between(instruction, instruction1) => todo!(),
    //                                                                    // Instruction::Opposite(instruction, instruction1) => todo!(),
    //                                                                    // Instruction::Symbol(_) => todo!(),
    //                 }
    //             }
    //         }
    //         Instruction::Between(left_inst, right_inst) => {
    //             let left_located = located_cached(
    //                 *left_inst.clone(),
    //                 inst_map,
    //                 location_cache,
    //                 seen,
    //                 depth + 1,
    //             );
    //             let right_located = located_cached(
    //                 *right_inst.clone(),
    //                 inst_map,
    //                 location_cache,
    //                 seen,
    //                 depth + 1,
    //             );
    //             for left_inst in &left_located {
    //                 for right_inst in &right_located {
    //                     println!("BETWEEN: {left_inst:?} - {right_inst:?}");
    //                     match (left_inst, right_inst) {
    //                         (
    //                             Instruction::Position(left_x, left_y),
    //                             Instruction::Position(right_x, right_y),
    //                         ) => {
    //                             location_cache.insert(
    //                                 target.clone(),
    //                                 ((left_x + right_x) / 2, (left_y + right_y) / 2),
    //                             );
    //                             out.push(Instruction::Position(
    //                                 (left_x + right_x) / 2,
    //                                 (left_y + right_y) / 2,
    //                             ))
    //                         }
    //                         _ => panic!("Between: [LEFT] {left_inst:?} [RIGHT] {right_inst:?}"),
    //                     }
    //                 }
    //             }
    //         }
    //         Instruction::Opposite(mid_inst, other_inst) => {
    //             let mid_located =
    //                 located_cached(*mid_inst.clone(), inst_map, location_cache, seen, depth + 1);
    //             let other_located = located_cached(
    //                 *other_inst.clone(),
    //                 inst_map,
    //                 location_cache,
    //                 seen,
    //                 depth + 1,
    //             );
    //             for mid_inst in &mid_located {
    //                 for other_inst in &other_located {
    //                     println!("BETWEEN: {mid_inst:?} - {other_inst:?}");
    //                     match (mid_inst, other_inst) {
    //                         (
    //                             Instruction::Position(left_x, left_y),
    //                             Instruction::Position(right_x, right_y),
    //                         ) => {
    //                             location_cache.insert(
    //                                 target.clone(),
    //                                 (2 * left_x - right_x, 2 * left_y - right_y),
    //                             );
    //                             out.push(Instruction::Position(
    //                                 2 * left_x - right_x,
    //                                 2 * left_y - right_y,
    //                             ))
    //                         }
    //                         _ => panic!("Between: [MID] {mid_inst:?} [OTHER] {other_inst:?}"),
    //                     }
    //                 }
    //             }
    //         }
    //         Instruction::Symbol(_) => panic!("SYMBOL POINTED TO BY SYMBOL"),
    //     }
    // }
    // out
}

pub fn part_1() -> Result<String, String> {
    let contents =
        fs::read_to_string("src/input/day7.txt").map_err(|_| String::from("File load error"))?;
    let instruction_map: HashMap<_, _> = get_multi_instruction_map(&contents)?;
    let mut cache = HashMap::new();
    let mut seen = HashSet::new();
    let shovel_location = located_cached(
        Instruction::Symbol(Box::from("SHOVEL")),
        &instruction_map,
        &mut cache,
        &mut seen,
        0,
    );
    let shovel_location = shovel_location
        .first()
        .ok_or_else(|| String::from("No SHOVEL location found"))?;
    // Ok(format!("{},{}", shovel_location.0, shovel_location.1))
    Ok(format!("{:?}", shovel_location))
}

pub fn part_2() -> Result<String, String> {
    let contents =
        fs::read_to_string("src/input/day7.txt").map_err(|_| String::from("File load error"))?;
    let instruction_map: HashMap<_, _> = get_multi_instruction_map(&contents)?;
    let mut cache = HashMap::new();
    let mut seen = HashSet::new();
    let x_location = located_cached(
        Instruction::Symbol(Box::from("SHOVEL")),
        &instruction_map,
        &mut cache,
        &mut seen,
        0,
    );
    for (symbol, location) in cache {
        println!("{symbol:?}: {location:?}");
    }
    println!("{:?}", x_location);
    // Ok(format!("{},{}", x_location.0, x_location.1))
    Ok(String::new())
}
