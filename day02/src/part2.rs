use std::{
    collections::HashMap,
    fs,
    str::{self, Chars},
};

use crate::part1;

pub fn solve(input: &str) -> i32 {
    let countacc = count(fs::read_to_string(input).unwrap().trim().chars());
    part1::program_distance(make_prog(&countacc).chars())
}

fn count(chars: Chars) -> HashMap<char, i32> {
    let mut countacc = HashMap::new();

    chars.for_each(|c| {
        if !countacc.contains_key(&c) {
            countacc.insert(c, 0);
        }
        countacc.insert(c, countacc.get(&c).unwrap() + 1);
    });

    return countacc;
}

fn make_prog(countacc: &HashMap<char, i32>) -> String {
    let pos_lookup = part1::make_hm();
    let mut ord = countacc.keys().map(|c| c.to_owned()).collect::<Vec<char>>();
    ord.sort_by(|a, b| {
        part1::step_distance(&pos_lookup, 'r', a.to_owned()).cmp(&part1::step_distance(
            &pos_lookup,
            'r',
            b.to_owned(),
        ))
    });
    ord.reverse();

    let mut prog = "".to_owned();
    ord.iter().for_each(|c| {
        prog.push_str(
            str::repeat(
                c.to_string().as_str(),
                countacc.get(c).unwrap().to_owned() as usize,
            )
            .as_str(),
        )
    });
    return prog;
}

#[cfg(test)]
mod test {
    use crate::{
        part1::program_distance,
        part2::{count, make_prog, solve},
    };

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample2.txt"), 55);
    }

    #[test]
    fn test_make_prog() {
        assert_eq!(make_prog(&count("rybryb".chars())), "rrbbyy");
        assert_eq!(make_prog(&count("vrvbvg".chars())), "rvvvbg");
    }

    #[test]
    fn test_make_prog_indirect() {
        assert_eq!(
            program_distance(make_prog(&count("rybryb".chars())).chars()),
            32
        );
        assert_eq!(
            program_distance(make_prog(&count("vrvbvg".chars())).chars()),
            33
        );
        assert_eq!(
            program_distance(make_prog(&count("groovyyoyo".chars())).chars()),
            55
        );
        assert_eq!(
            program_distance(make_prog(&count("roygbvroygbvroygbv".chars())).chars()),
            103
        );
    }
}
