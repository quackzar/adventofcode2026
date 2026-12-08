#![feature(coroutines, coroutine_trait, stmt_expr_attributes, gen_blocks)]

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
    gen move {
        let mut stack = Vec::new();
        stack.push(barcode.to_smallvec());

        while let Some(barcode) = stack.pop() {
            if let Some(i) = barcode
                .iter()
                .enumerate()
                .find(|(_, c)| **c == b'?')
                .map(|(i, _)| i)
            {
                for c in b"roygbv" {
                    let mut barcode = barcode.clone();
                    barcode[i] = *c;
                    stack.push(barcode)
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
                    // let variant = str::from_utf8(&variant).unwrap();
                    // let pat = &variant[..i];
                    // let barcode = str::from_utf8(barcode).unwrap();
                    // println!("[{barcode}] Got {i} with {variant} and pattern {pat}");
                    best = best.min(i);
                }
            }
        }
        sum += best as u64;
    }
    sum
}
fn solve2(input: &str) -> u64 {
    let barcode = input.lines().join("").into_bytes();


    let len = barcode.len();
    println!("{len}");

    0
    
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

    #[test]
    fn part1() {
        assert_eq!(solve1(INPUT), 16);
    }

    const INPUT2: &str = "\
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
    fn part2() {
        assert_eq!(solve2(INPUT2), 16);
    }
}
