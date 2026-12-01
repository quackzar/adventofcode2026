use itertools::Itertools;
use ahash::HashMap;

fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let res = solve1(&input);
    println!("Solution 1: {res}");
    let res = solve2(&input);
    println!("Solution 2: {res}");
}


fn solve1(input: &str) -> u64 {
    let input : Vec<_> = input.lines().map(str::parse::<u16>).try_collect().unwrap();

    let mut map = HashMap::<u16, u16>::default();
    for id in input {
        *map.entry(id).or_default() += 1;
    }

    let [a,b,c]= map.iter()
        .sorted_by_key(|(_id, count)| **count)
        .rev()
        .map(|(id, _)| *id as u64)
        .take(3).collect_array().unwrap();

    a * b * c
}

fn solve2(input: &str) -> u64 {
    let input : Vec<_> = input.lines().map(str::parse::<u16>).try_collect().unwrap();

    let mut map = HashMap::<u16, u16>::default();
    for id in input {
        *map.entry(id).or_default() += 1;
    }

    let [a,b,c]= map.iter()
        .sorted_by_key(|(_id, count)| **count)
        .map(|(id, _)| *id as u64)
        .take(3).collect_array().unwrap();

    a * b * c
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1() {
        assert_eq!(solve1(INPUT), 186276);
    }

    #[test]
    fn part2() {
        assert_eq!(solve2(INPUT), 193050);
    }
}
