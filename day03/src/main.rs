use std::collections::HashSet;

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
    let trees : HashSet<(i16, i16)> = input.lines()
        .enumerate()
        .flat_map(|(i, line)| 
            line.as_bytes()
            .iter()
            .enumerate()
            .filter(|(_, x)| **x == b'#')
            .map(move |(j, _)| (i as i16,j as i16))
            ).collect();

    let mut cnt = 0;
    for (x, y) in trees.iter().copied() {
        let n = x.max(y);

        for i in 1..=n {
            if trees.contains(&(x - i, y - i))
                && trees.contains(&(x, y - i))
                && trees.contains(&(x - i, y))
            {
                cnt += 1;
            }
        }
    }

    cnt
}

fn solve2(input: &str) -> u64 {
    let trees : HashSet<(i16, i16)> = input.lines()
        .enumerate()
        .flat_map(|(i, line)| 
            line.as_bytes()
            .iter()
            .enumerate()
            .filter(|(_, x)| **x == b'#')
            .map(move |(j, _)| (i as i16,j as i16))
            ).collect();

    let mut cnt = 0;
    for (x, y) in trees.iter().copied() {
        let n = x.max(y);


        for i in 1..=n {
            for r in 0..n {
                let proj = |i,j| {
                    let cos = 0;
                    let sin = 1;
                    let i = i*cos - r;
                    let j = r + j*cos;
                    (x+i,y+j)
                };


                if trees.contains(&proj(- i, - i))
                    && trees.contains(&proj(0, - i))
                    && trees.contains(&proj(- i, 0))
                {
                    cnt += 1;
                }
            }
            // TODO: Project in all rotation
        }
    }

    cnt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input = "\
#...#
.....
.....
.....
#...#
";
        assert_eq!(solve1(input), 1);

        let input = "\
.#..#
.....
.....
.#..#
.....
";
        assert_eq!(solve1(input), 1);

        let input = "\
.....
.....
.##..
.##..
.....
";
        assert_eq!(solve1(input), 1);

        let input = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(solve1(input), 1);

        let input = "\
#..#
.##.
.##.
#..#
";
        assert_eq!(solve1(input), 2);

        let input = "\
#...#
.....
..#.#
.....
#.#.#
";
        assert_eq!(solve1(input), 2);

        let input = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        assert_eq!(solve1(input), 2);

        let input = "\
.##..
.##.#
.....
#.##.
..##.
";
        assert_eq!(solve1(input), 2);

        let input = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_eq!(solve1(input), 5);

        let input = "\
#####
#####
#####
#####
#####
";
        assert_eq!(solve1(input), 30);
    }

    #[test]
    fn part2() {
        let input = "\
....#..
.......
#......
.......
......#
.......
..#....
";
        assert_eq!(solve2(input), 1);
    }
}
