use std::{collections::HashMap, fs};

pub fn solve(input: &str) -> i32 {
    let mut acc: HashMap<i32, i32> = HashMap::new();
    fs::read_to_string(input)
        .unwrap()
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .for_each(|l| {
            if !acc.contains_key(&l) {
                acc.insert(l, 0);
            }
            let val = acc.get(&l).unwrap();
            acc.insert(l, val + 1);
        });
    let mut ids = acc.keys().map(|id| id.to_owned()).collect::<Vec<i32>>();
    ids.sort_by(|a, b| acc.get(a).unwrap().cmp(acc.get(b).unwrap()));
    ids.reverse();
    ids[0..3]
        .into_iter()
        .map(|e| e.to_owned())
        .reduce(|acc, elem| acc * elem)
        .unwrap()
        .to_owned()
}

#[cfg(test)]
mod test {
    use crate::part1::solve;

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample.txt"), 186276);
    }
}
