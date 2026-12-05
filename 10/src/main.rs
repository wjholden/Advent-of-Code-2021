use std::fmt::Display;

// Advent of Code 2021 Day 10.
// Huh. This might have been my fastest solve ever. Like...20 minutes for both parts. I liked this one!
fn main() {
    let p = Puzzle::new(include_str!("../../puzzles/day10.txt"));
    let (part1, part2) = p.solve();
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

pub trait Solver<P1: Display = usize, P2: Display = usize> {
    fn new(input: &str) -> Self;
    fn solve(&self) -> (P1, P2);
}

pub struct Puzzle(String);

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        Self(input.trim().to_owned())
    }

    fn solve(&self) -> (usize, usize) {
        let mut part1 = 0;
        let mut part2_scores = Vec::new();

        'outer: for line in self.0.lines() {
            let mut stack = Vec::new();
            for c in line.chars() {
                if matches!(c, '(' | '[' | '{' | '<') {
                    stack.push(c);
                    continue;
                }
                let mismatch = match (stack.pop(), c) {
                    (None, _) => true,
                    (Some('('), ')') | (Some('['), ']') | (Some('{'), '}') | (Some('<'), '>') => {
                        false
                    }
                    _ => true,
                };
                if mismatch {
                    part1 += match c {
                        ')' => 3,
                        ']' => 57,
                        '}' => 1197,
                        '>' => 25137,
                        _ => panic!("unexpected mismatch on {c}"),
                    };
                    continue 'outer;
                }
            }
            // If we get here then we have an incomplete string to close.
            let mut score = 0;
            while let Some(c) = stack.pop() {
                score = score * 5
                    + match c {
                        '(' => 1,
                        '[' => 2,
                        '{' => 3,
                        '<' => 4,
                        _ => panic!("unexpected open tag {c}"),
                    }
            }
            part2_scores.push(score);
        }

        let n = part2_scores.len();
        assert_eq!(n % 2, 1);
        // We can do even better than sorting (all) the results!
        part2_scores.select_nth_unstable(n / 2);
        let part2 = part2_scores[n / 2];

        (part1, part2)
    }
}

#[cfg(test)]
mod syntax_scoring {
    use super::*;
    const SAMPLE: &str = include_str!("../example.txt");
    #[test]
    fn test() {
        let p = Puzzle::new(SAMPLE);
        assert_eq!(p.solve().0, 6 + 57 + 1197 + 25137)
    }
}
