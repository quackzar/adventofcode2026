use itertools::{Itertools, repeat_n};
use std::{fmt::Octal, iter::Peekable};

fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let res = solve1(&input);
    println!("Solution 1: {res}");
    let res = solve2(&input);
    println!("Solution 2: {res}");
}

#[derive(Clone, Copy)]
enum Inst {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

impl std::fmt::Debug for Inst {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append(arg0) => write!(f, "[{arg0}]"),
            Self::Multiply(arg0) => write!(f, "[*{arg0}]"),
            Self::Divide(arg0) => write!(f, "[/{arg0}]"),
            Self::Replace { from, to } => write!(f, "[{from}->{to}]"),
            Self::Octal => write!(f, "[oct]"),
            Self::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn execute(prg: impl Iterator<Item = Inst>) -> u64 {
    let mut screen = vec![];
    for inst in prg {
        match inst {
            Inst::Append(a) => screen.push(a),
            Inst::Multiply(a) => {
                let mut num: u32 = screen.iter()
                    .copied()
                    .rev()
                    .enumerate()
                    .map(|(i, d)| d as u32 * 10u32.pow(i as u32))
                    .sum();
                num *= a as u32;
                screen.clear();
                while num > 10 {
                    screen.push((num % 10) as u8);
                    num /= 10;
                }
                screen.push(num as u8);
                screen.reverse()
            },
            Inst::Divide(a) => {
                let mut num: u32 = screen.iter()
                    .copied()
                    .rev()
                    .enumerate()
                    .map(|(i, d)| d as u32 * 10u32.pow(i as u32))
                    .sum();

                num /= a as u32;
                screen.clear();
                while num > 10 {
                    screen.push((num % 10) as u8);
                    num /= 10;
                }
                screen.push(num as u8);
                screen.reverse()
            },
            Inst::Replace { from, to } => {
                for c in screen.iter_mut() {
                    if *c == from { *c = to }
                }
            },
            Inst::Octal => {
                let mut acc: u32 = screen.iter()
                    .copied()
                    .rev()
                    .enumerate()
                    .map(|(i, d)| d as u32 * 10u32.pow(i as u32))
                    .sum();

                screen.clear();
                while acc > 8 {
                    screen.push((acc % 8) as u8);
                    acc /= 8;
                }
                screen.push((acc % 8) as u8);
                screen.reverse();
            },
            Inst::Backspace => {
                screen.pop();
            },
        }

        // let s: Vec<u8> = screen.iter().map(|x| x + 48).collect();
        // let state = str::from_utf8(&s).unwrap();
        // println!("state = {state}");
    }
    screen.iter_mut().for_each(|x| *x += 48);
    str::from_utf8(&screen).unwrap().parse::<u64>().unwrap_or_default()
}

fn solve1(input: &str) -> u64 {
    let buttons = parse(input);
    repeat_n(buttons.iter().copied(), 3).multi_cartesian_product()
        .chain(repeat_n(buttons.iter().copied(), 2).multi_cartesian_product())
        .chain(repeat_n(buttons.iter().copied(), 1).multi_cartesian_product())
        .map(|prg| {
        execute(prg.into_iter())
    }).unique().sum()
}
fn solve2(input: &str) -> u64 { todo!() }



fn parse_single<I: Iterator<Item = u8>>(mut iter: Peekable<I>) -> Option<Inst> {
    let Some(b'[') = iter.next() else { return None };
    let op = iter.next().unwrap();
    let inst = match op {
        b'*' => Inst::Multiply( iter.next().unwrap() - 48 ),
        b'/' => Inst::Divide( iter.next().unwrap() - 48 ),
        b'o' => {
            let Some(b'c') = iter.next() else { panic!() };
            let Some(b't') = iter.next() else { panic!() };
            Inst::Octal
        },
        b'b' => {
            let Some(b'k') = iter.next() else { panic!() };
            let Some(b's') = iter.next() else { panic!() };
            let Some(b'p') = iter.next() else { panic!() };
            Inst::Backspace
        },
        x @ b'0'..=b'9' => {

            if let Some(b'-') = iter.peek() {
                iter.next();
                let Some(b'>') = iter.next() else { panic!() };
                let x = x - 48;
                let y = iter.next().unwrap() - 48;
                Inst::Replace { from: x, to: y }
            } else {
                Inst::Append(x - 48)
            }
        }
        _ => unreachable!("bad symbol {op}")
    };

    match iter.next() {
        Some(b']') => {}
        x => panic!("no ], was {x:?}"),
    }

    Some(inst)

}

fn parse(input: &str) -> Vec<Inst> {
    input.as_bytes()
        .iter()
        .copied()
        .filter(|c| !c.is_ascii_whitespace())
        .batching(|i| parse_single(i.peekable()))
        .collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";


    #[test]
    fn sanity() {
        const MACHINES: &str = "\
1: [9][oct][bksp]
2: [9][/2][/2]
4: [9][/2]
5: [9][oct][/2]
8: [9][*9][bksp]
9: [9]
11: [9][oct]
13: [9][oct][oct]
36: [9][/2][*9]
40: [9][*9][/2]
49: [9][9][/2]
81: [9][*9]
89: [9][*9][1->9]
99: [9][9]
119: [9][oct][9]
121: [9][*9][oct]
143: [9][9][oct]
729: [9][*9][*9]
819: [9][*9][9]
891: [9][9][*9]
999: [9][9][9]";
        fn machines() -> Vec<(u32, Vec<Inst>)> {
            MACHINES.lines().map(|input|  {
                let (num, rest) = input.split_once(":").unwrap();
                let num : u32 = num.parse().unwrap();
                let buttons = rest.as_bytes()
                    .iter()
                    .copied()
                    .filter(|x| !x.is_ascii_whitespace())
                    .peekable()
                    .batching(|i| parse_single(i.peekable()))
                    .collect();
                (num, buttons)
            }).collect()
        }

        for (expected, prg) in machines() {
            let res = execute(prg.iter().copied());
            println!("{expected}: {prg:?} was {res}");
            assert_eq!(res, expected as u64);
        }
    }


    #[test]
    fn part1() {
        assert_eq!(solve1(INPUT), 4268);
    }

    #[test]
    fn octal() {
        let prg = vec![ Inst::Append(1), Inst::Append(2), Inst::Append(3), Inst::Octal ];
        let res = execute(prg.iter().copied());
        assert_eq!(res, 173);
    }
    #[test]
    fn octal2() {
        let prg = vec![  Inst::Append(1), Inst::Append(2), Inst::Append(3), Inst::Octal, Inst::Octal ];
        let res = execute(prg.iter().copied());
        assert_eq!(res, 255);
    }

    #[test]
    fn octal3() {
        let prg = vec![Inst::Append(9), Inst::Octal ];
        let res = execute(prg.iter().copied());
        assert_eq!(res, 11);
    }


    // #[test]
    // fn part2() {
    //     assert_eq!(solve2(INPUT), todo!());
    // }
}
