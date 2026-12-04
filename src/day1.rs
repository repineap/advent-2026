use std::cmp::Reverse;
use std::fs;
use std::io;
use std::collections::HashMap;

pub fn part_1() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day1.txt")?;
    let mut nums_map: HashMap<u64, u64> = HashMap::new();
    for num in contents.lines().flat_map(|n| n.parse::<u64>()) {
        *nums_map.entry(num).or_default() += 1u64;
    }
    let mut nums_vec = nums_map.into_iter().collect::<Vec<_>>();
    nums_vec.sort_by_key(|&(_, count)| Reverse(count));
    
    Ok(nums_vec.into_iter().take(3).map(|(n, _)| n).product())
}

pub fn part_2() -> Result<u64, io::Error> {
    let contents = fs::read_to_string("src/input/day1.txt")?;
    let mut nums_map: HashMap<u64, u64> = HashMap::new();
    for num in contents.lines().flat_map(|n| n.parse::<u64>()) {
        *nums_map.entry(num).or_default() += 1u64;
    }
    let mut nums_vec = nums_map.into_iter().collect::<Vec<_>>();
    nums_vec.sort_by_key(|&(_, count)| Reverse(count));
    
    Ok(nums_vec.into_iter().rev().take(3).map(|(n, _)| n).product())
}
