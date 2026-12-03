use std::{collections::HashMap, fs, str::Chars};

pub fn solve(input: &str) -> i32 {
    program_distance(fs::read_to_string(input).unwrap().trim().chars())
}

fn program_distance(chars: Chars) -> i32 {
    let board = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos_lookup: HashMap<char, usize> = HashMap::new();
    for i in 0..board.len() {
        pos_lookup.insert(board[i], i);
    }
    let mut pos: char = 'r';
    chars
        .map(|c| {
            let res = step_distance(&pos_lookup, pos, c);
            pos = c;
            return res as i32;
        })
        .sum()
}

fn step_distance(pos_lookup: &HashMap<char, usize>, curr: char, next: char) -> usize {
    let start = pos_lookup.get(&curr).unwrap();
    let end = pos_lookup.get(&next).unwrap();
    if start < end {
        end - start
    } else if start == end {
        pos_lookup.len()
    } else {
        pos_lookup.len() - start + end
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use crate::part1::{program_distance, solve, step_distance};

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample.txt"), 35);
    }

    #[test]
    fn test_program_distance() {
        assert_eq!(program_distance("roygbv".chars()), 11);
        assert_eq!(program_distance("vbgyor".chars()), 30);
        assert_eq!(program_distance("vvvvvv".chars()), 35);
    }

    #[test]
    fn test_step_distance() {
        let board = vec!['r', 'o', 'y', 'g', 'b', 'v'];
        let mut pos_lookup: HashMap<char, usize> = HashMap::new();
        for i in 0..board.len() {
            pos_lookup.insert(board[i], i);
        }

        assert_eq!(step_distance(&pos_lookup, 'r', 'o'), 1);
        assert_eq!(step_distance(&pos_lookup, 'o', 'b'), 3);
        assert_eq!(step_distance(&pos_lookup, 'b', 'b'), 6);
        assert_eq!(step_distance(&pos_lookup, 'b', 'v'), 1);
        assert_eq!(step_distance(&pos_lookup, 'v', 'b'), 5);
    }
}
