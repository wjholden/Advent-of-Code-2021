use std::collections::{HashSet, VecDeque};

use ndarray::Array2;

const PUZZLE: &str = include_str!("../../puzzles/day09.txt");

// So...this is one of those "good enough to earn both stars" solutions, not
// intended to be my cleanest or fastest possible work.
fn main() {
    let a = parse(PUZZLE.trim());
    println!("Part 1: {}", part1(&a));
    println!("Part 2: {}", part2(&a));
}

fn parse(input: &str) -> Array2<char> {
    let mut lines = 0;
    let mut v = Vec::<char>::new();
    for line in input.lines() {
        v.extend(line.chars());
        lines += 1;
    }
    let a = Array2::from_shape_vec((lines, v.len() / lines), v);
    a.unwrap()
}

fn low_points(a: &Array2<char>) -> Vec<(usize, usize)> {
    let mut points = Vec::new();
    let up = |r: usize, c: usize| a.get((r.wrapping_sub(1), c));
    let down = |r: usize, c: usize| a.get((r.wrapping_add(1), c));
    let left = |r: usize, c: usize| a.get((r, c.wrapping_sub(1)));
    let right = |r: usize, c: usize| a.get((r, c.wrapping_add(1)));

    for row in 0..a.nrows() {
        for col in 0..a.ncols() {
            let x = a[(row, col)];
            let u = if let Some(&y) = up(row, col)
                && y <= x
            {
                false
            } else {
                true
            };
            let d = if let Some(&y) = down(row, col)
                && y <= x
            {
                false
            } else {
                true
            };
            let l = if let Some(&y) = left(row, col)
                && y <= x
            {
                false
            } else {
                true
            };
            let r = if let Some(&y) = right(row, col)
                && y <= x
            {
                false
            } else {
                true
            };
            if u && d && l & r {
                points.push((row, col));
            }
        }
    }
    points
}

fn part1(a: &Array2<char>) -> usize {
    low_points(a)
        .iter()
        .map(|&(r, c)| ((a[(r, c)] as u8) - ('0' as u8)) as usize + 1)
        .sum()
}

fn part2(a: &Array2<char>) -> usize {
    let mut sizes: Vec<_> = low_points(a).iter().map(|&p| bfs(a, p)).collect();
    sizes.sort();
    sizes.reverse();
    sizes[..3].iter().product()
}

fn bfs(a: &Array2<char>, start: (usize, usize)) -> usize {
    let mut area = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back(start);
    while let Some((row, col)) = frontier.pop_front() {
        let inserted = area.insert((row, col));
        if !inserted {
            continue;
        }
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let r = row.saturating_add_signed(dr);
            let c = col.saturating_add_signed(dc);
            if area.contains(&(r, c)) {
                continue;
            }
            if let Some(&y) = a.get((r, c))
                && y < '9'
            {
                frontier.push_back((r, c));
            }
        }
    }
    area.len()
}

#[cfg(test)]
mod smoke_basin {
    use super::*;
    const SAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test1() {
        assert_eq!(part1(&parse(SAMPLE.trim())), 15)
    }

    #[test]
    fn test2() {
        assert_eq!(part2(&parse(SAMPLE.trim())), 9 * 14 * 9)
    }
}
