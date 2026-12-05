fn main() {
    let mut part1 = 0;
    let mut part2 = 0;

    const PUZZLE: &str = include_str!("../../puzzles/day08.txt");
    for line in PUZZLE.trim().lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        let numbers = Number::deduce(&words[..10]);
        let mut value = 0;

        for s in &words[11..] {
            match s.len() {
                2 | 4 | 3 | 7 => part1 += 1,
                _ => (),
            }
            let d = Number::new(s);
            let i = numbers.iter().position(|n| *n == d).unwrap();
            value = value * 10 + i;
        }
        
        part2 += value;
    }
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Number(u8);

impl Number {
    fn new(s: &str) -> Self {
        let mut value = 0;
        for b in s.as_bytes() {
            let bit = b - b'a';
            value |= 1 << bit;
        }
        Self(value)
    }
    
    fn similarity(&self, other: &Self) -> u32 {
        (self.0 & other.0).count_ones()
    }
    
    fn bits(&self) -> u32 {
        self.0.count_ones()
    }
    
    fn deduce(digits: &[&str]) -> Vec<Self> {
        assert_eq!(digits.len(), 10);
        let mut v: Vec<Self> = Vec::from_fn(10, |_| Number(0));
        let mut unknowns: Vec<Self> = Vec::new();
        
        for d in digits.iter() {
            let n = Number::new(d);
            assert_eq!(n.bits() as usize, d.len());
            let i = match n.bits() {
                2 => Some(1),
                4 => Some(4),
                3 => Some(7),
                7 => Some(8),
                _ => None,
            };
            if let Some(i) = i {
                v[i] = n;
            } else {
                unknowns.push(n);
            }
        }
        
        // Now we know which ones are 1, 4, 7, and 8.
        // We can figure out the 9 from the 4.
        // The 9 is one of only three unknowns with six bits set.
        assert_eq!(3, unknowns.iter().filter(|n| n.bits() == 6).count());
        // The similarity of 4 and 9 is 4, 4 and 6 is 3, and 4 and 0 is 3.
        for (index, n) in unknowns.iter().enumerate() {
            if n.bits() == 6 && n.similarity(&v[4]) == 4 {
                v[9] = *n;
                unknowns.swap_remove(index);
                break;
            }
        }
        assert_ne!(v[9], Number(0));
        
        // Now we can figure out the 2 from the 9.
        assert_eq!(3, unknowns.iter().filter(|n| n.bits() == 5).count());
        // The similarity of 9 and 2 is 4, 9 and 3 is 5, and 9 and 5 is 5.
        for (index, n) in unknowns.iter().enumerate() {
            if n.bits() == 5 && n.similarity(&v[9]) == 4 {
                v[2] = *n;
                unknowns.swap_remove(index);
                break;
            }
        }
        assert_ne!(v[2], Number(0));
        
        // We can get the 5 from the 2.
        for (index, n) in unknowns.iter().enumerate() {
            if n.similarity(&v[2]) == 3 {
                v[5] = *n;
                unknowns.swap_remove(index);
                break;
            }
        }
        assert_ne!(v[5], Number(0));
        
        // Now the 3 is the only remaining unknown with 5 bits set.
        for (index, n) in unknowns.iter().enumerate() {
            if n.bits() == 5 {
                v[3] = *n;
                unknowns.swap_remove(index);
                break;
            }
        }
        assert_ne!(v[3], Number(0));
        
        // The 6 is just one different from the 5.
        for (index, n) in unknowns.iter().enumerate() {
            if n.similarity(&v[5]) == 5 {
                v[6] = *n;
                unknowns.swap_remove(index);
                break;
            }
        }
        assert_ne!(v[6], Number(0));
        
        // And now there is just one left: the 0.
        assert_eq!(1, unknowns.len());
        v[0] = unknowns.pop().unwrap();
        
        v
    }
}
