use std::{cmp, fs};

pub fn solve(input: &str) -> i32 {
    grid_count(
        &fs::read_to_string(input)
            .unwrap()
            .trim()
            .lines()
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect::<Vec<Vec<char>>>(),
    )
}

fn grid_count(grid: &Vec<Vec<char>>) -> i32 {
    let mut count = 0;
    for y in 0..grid.len() - 1 {
        for x in 0..grid[y].len() - 1 {
            if grid[y][x] == '#' {
                for tx in 1..cmp::min(grid[y].len() - x, grid.len() - y) {
                    if grid[y][x + tx] == '#'
                        && grid[y + tx][x] == '#'
                        && grid[y + tx][x + tx] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod test {
    use crate::part1::{grid_count, solve};

    #[test]
    fn test_solve() {
        assert_eq!(solve("sample.txt"), 30);
    }

    #[test]
    fn test_grid_count() {
        assert_eq!(
            grid_count(&bwaa(
                "
#...#
.....
.....
.....
#...#"
            )),
            1
        );

        assert_eq!(
            grid_count(&bwaa(
                "
.#..#
.....
.....
.#..#
.....
            "
            )),
            1
        );

        assert_eq!(
            grid_count(&bwaa(
                "
.....
.....
.##..
.##..
.....
            "
            )),
            1
        )
    }

    fn bwaa(input: &str) -> Vec<Vec<char>> {
        input
            .trim()
            .lines()
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect()
    }
}
