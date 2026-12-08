#![feature(coroutines, gen_blocks)]

use std::collections::VecDeque;

use itertools::Itertools;
use smallvec::{SmallVec, ToSmallVec};


fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let res = solve1(&input);
    println!("Solution 1: {res}");
    let res = solve2(&input);
    println!("Solution 2: {res}");
}

fn variants(barcode: &[u8]) -> impl Iterator<Item = SmallVec<[u8; 12]>> {
    let mut colors: Vec<u8> = barcode
        .iter()
        .copied()
        .unique()
        .filter(|c| *c != b'?')
        .collect();

    if colors.is_empty() {
        colors.push(b'r');
    }

    gen move {
        let mut queue = VecDeque::new();
        queue.push_back(barcode.to_smallvec());

        while let Some(barcode) = queue.pop_front() {
            if let Some(i) = barcode
                .iter()
                .enumerate()
                .find(|(_, c)| **c == b'?')
                .map(|(i, _)| i)
            {
                for c in &colors {
                    let mut barcode = barcode.clone();
                    barcode[i] = *c;
                    queue.push_back(barcode)
                }
            } else {
                yield barcode;
            }
        }
    }
}

fn solve1(input: &str) -> u64 {
    let mut sum = 0;
    for barcode in input.lines().map(|l| l.as_bytes()) {
        let mut best = usize::MAX;
        for variant in variants(barcode) {
            let n = variant.len();
            for i in 1..=n {
                if variant[..i].iter().cycle().zip(&variant).all(|(x,y)| *x == *y) {
                    best = best.min(i);
                }
            }
        }
        sum += best as u64;
    }
    sum
}
fn solve2(input: &str) -> u64 {
    let barcode: Vec<u8> = input.lines().join("").into_bytes();
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const INPUT2: &str = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn part1() {
        assert_eq!(solve1(INPUT), 16);
    }

    // #[test]
    // fn part2() {
    //     assert_eq!(solve2(INPUT), todo!());
    // }
}
