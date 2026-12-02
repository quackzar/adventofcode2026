fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let res = solve1(&input);
    println!("Solution 1: {res}");
    let res = solve2(&input);
    println!("Solution 2: {res}");
}

fn c2p(c: u8) -> Option<u8> {
    let i = match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => return None,
    };
    Some(i)
}
fn dist(p1: u8, p2: u8) -> u8 {
    if p2 > p1 {
        p2 - p1
    } else {
        p2 + (6 - p1)
    }
}

fn solve1(input: &str) -> u64 {
    let prg: Vec<u8> = input.as_bytes().iter().copied().filter_map(c2p).collect();
    let mut pos = 0;
    let mut travelled = 0;
    for next_wp in prg {
        travelled += dist(pos, next_wp) as u64;
        pos = next_wp
    }

    travelled
}

fn solve2(input: &str) -> u64 {
    let mut prg: Vec<u8> = input.as_bytes().iter().copied().filter_map(c2p).collect();

    prg.sort();
    prg.reverse();
    prg.push(0);

    let mut travelled = 0;
    while let Some(pos) = prg.pop() {
        prg.sort_by(|a,b| {
            dist(pos, *a).cmp(&dist(pos, *b))
        });

        if let Some(c2) = prg.last() {
            travelled += dist(pos, *c2) as u64;
        }
    }

    travelled
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn part1() {
        assert_eq!(solve1("obbvb"), 16);
        assert_eq!(solve1("roygbv"), 11);
        assert_eq!(solve1("vbgyor"), 30);
        assert_eq!(solve1("vvvvvv"), 35);
    }


    #[test]
    fn part2() {
        assert_eq!(solve2("rybryb"), 32);
        assert_eq!(solve2("vrvbvg"), 33);
        assert_eq!(solve2("groovyyoyo"), 55);
        assert_eq!(solve2("roygbvroygbvroygbv"), 103);
    }
}
