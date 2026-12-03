//

use std::fs;
use std::time::Instant;

fn main() {
    let start = Instant::now();
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");
    let width = contents.lines().next().unwrap().len();
    let mut count = 0;

    let grid: Vec<u8> = contents.lines().flat_map(|line| line.bytes()).collect();

    for (i, line) in contents.lines().enumerate() {
        for (j, char) in line.chars().enumerate() {
            if char == '#' {
                for k in 1..(width - j) {
                    if k + i >= width {
                        continue;
                    }
                    let top_right = grid[i * width + k + j];
                    let bottom_left = grid[(k + i) * width + j];
                    let bottom_right = grid[(k + i) * width + k + j];
                    if top_right == b'#' && bottom_left == b'#' && bottom_right == b'#' {
                        count += 1;
                    }
                }
            }
        }
    }

    let time1 = start.elapsed().as_nanos();

    println!("Solution part 1: {}", count);
    println!("Time part 1: {}", time1);
}
