use std::fs;

use crate::part1::barcode_pattern;

pub fn solve(input: &str) -> usize {
    barcode_pattern(
        fs::read_to_string(input)
            .unwrap()
            .replace("\n", "")
            .replace("\r", "")
            .replace(" ", "")
            .as_str(),
    )
    .len()
}

#[cfg(test)]
mod test {
    use crate::part2::solve;

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample2.txt"), 16);
    }
}
