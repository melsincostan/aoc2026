use std::{
    cmp::{self},
    fs,
};

pub fn solve(input: &str) -> usize {
    fs::read_to_string(input)
        .unwrap()
        .lines()
        .map(|l| barcode_pattern(l.trim()).len())
        .sum()
}

pub fn barcode_pattern(barcode: &str) -> String {
    for i in 1..barcode.len() {
        if patmat(subslp(barcode, i)) {
            let mut abc = "?".repeat(i);
            for item in subslp(barcode, i) {
                abc = merge(abc.as_str(), &item);
            }
            return abc;
        }
    }
    barcode.to_string()
}

fn patmat(sub: Vec<String>) -> bool {
    let mut last = "".to_string();
    for pat in sub {
        if last.len() != 0 {
            if !sub_eq(last.as_str(), pat.as_str()) {
                return false;
            } else {
                (merge(last.as_str(), pat.as_str())).clone_into(&mut last);
            }
        } else {
            pat.clone_into(&mut last);
        }
    }
    true
}

fn subslp(barcode: &str, len: usize) -> Vec<String> {
    if len >= barcode.len() {
        return vec![barcode.to_string()];
    }
    let mut res: Vec<&str> = vec![];
    for i in (0..barcode.len()).step_by(len) {
        res.push(barcode.get(i..(cmp::min(i + len, barcode.len()))).unwrap());
    }
    pad(res, len)
}

fn pad(code: Vec<&str>, len: usize) -> Vec<String> {
    code.iter()
        .map(|c| (c.to_string() + "?".repeat(len - c.len()).as_str()))
        .collect::<Vec<String>>()
}

fn merge(a: &str, b: &str) -> String {
    a.chars()
        .zip(b.chars())
        .map(|v| chars_merge(v.0, v.1))
        .collect()
}

fn chars_merge(a: char, b: char) -> char {
    if !chars_eq(a, b) {
        panic!("non-equal chars passed for merging: '{}' '{}'", a, b);
    }
    if a == '?' {
        b
    } else {
        a
    }
}

fn sub_eq(a: &str, b: &str) -> bool {
    a.chars()
        .zip(b.chars())
        .map(|v| chars_eq(v.0, v.1))
        .reduce(|acc, val| acc && val)
        .unwrap()
}

fn chars_eq(a: char, b: char) -> bool {
    a == b || a == '?' || b == '?'
}

#[cfg(test)]
mod test {
    use crate::part1::{barcode_pattern, chars_eq, merge, patmat, solve, sub_eq, subslp};

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample.txt"), 16);
    }

    #[test]
    fn test_barcode_pattern() {
        assert_eq!(barcode_pattern("rgbrgbrgbr"), "rgb");
        assert_eq!(barcode_pattern("?rv"), "vr");
        assert_eq!(barcode_pattern("o??v???y"), "o?yv?");
        assert_eq!(barcode_pattern("??bg?v??"), "?vbg");
        assert_eq!(barcode_pattern("??b?????"), "b");
        assert_eq!(barcode_pattern("???"), "?")
    }

    #[test]
    fn test_chars_eq() {
        assert!(chars_eq('r', 'r'));
        assert!(chars_eq('r', '?'));
        assert!(chars_eq('?', 'r'));
        assert!(!chars_eq('r', 'b'));
    }

    #[test]
    fn test_subslp() {
        assert_eq!(
            subslp("rgbrgbrgbr", 1),
            vec!["r", "g", "b", "r", "g", "b", "r", "g", "b", "r"]
        );
        assert_eq!(subslp("rgbrgbrgbr", 2), vec!["rg", "br", "gb", "rg", "br"]);
        assert_eq!(subslp("rgbrgbrgbr", 3), vec!["rgb", "rgb", "rgb", "r??"]);
        assert_eq!(subslp("rgbrgbrgbr", 10), vec!["rgbrgbrgbr"]);
        assert_eq!(subslp("rgbrgbrgbr", 11), vec!["rgbrgbrgbr"]);
    }

    #[test]
    fn test_sub_eq() {
        assert!(sub_eq("rgb", "rgb"));
        assert!(sub_eq("rgb", "???"));
        assert!(sub_eq("r?b", "?g?"));
        assert!(sub_eq("???", "rgb"));
        assert!(!sub_eq("r??", "b??"));
    }

    #[test]
    fn test_patmat() {
        assert!(patmat(subslp("rgbrgbrgbr", 3)));
        assert!(!patmat(subslp("rgbrgbrgbr", 2)));
        assert!(!patmat(subslp("o??v???y", 1)));
        assert!(!patmat(subslp("?vv????r", 2)));
    }

    #[test]
    fn test_merge() {
        assert_eq!(merge("r?b", "?g?"), "rgb");
        assert_eq!(merge("???", "rgb"), "rgb");
        assert_eq!(merge("rgb", "???"), "rgb");
        assert_eq!(merge("rgb", "rgb"), "rgb");
    }

    #[test]
    #[should_panic]
    fn test_invalid_merges() {
        merge("rgb", "bgr");
    }
}
