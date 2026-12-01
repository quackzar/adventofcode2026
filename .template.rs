fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let res = solve1(&input);
    println!("Solution 1: {res}");
    let res = solve2(&input);
    println!("Solution 2: {res}");
}


fn solve1(input: &str) -> u64 { todo!() }
fn solve2(input: &str) -> u64 { todo!() }

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "";

    #[test]
    fn part1() {
        assert_eq!(solve1(INPUT), todo!());
    }

    #[test]
    fn part2() {
        assert_eq!(solve2(INPUT), todo!());
    }
}
