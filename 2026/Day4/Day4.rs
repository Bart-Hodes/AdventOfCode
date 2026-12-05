use std::fs;
use std::time::Instant;

fn check_line(line: &[u8]) -> usize {
    if line.len() == 0 {
        return 1;
    }

    let len = line.len();

    for slice_size in 1..(len + 1) {
        if check_slice(line, slice_size) {
            return slice_size;
        }
    }
    return 0;
}

fn check_slice(line: &[u8], slice_size: usize) -> bool {
    let mut current_sequence: Vec<u8> = vec![b'?'; slice_size];

    for i in 0..line.len() {
        if line[i] == b'?' {
            continue;
        }
        if current_sequence[i % slice_size] == b'?' {
            current_sequence[i % slice_size] = line[i];
        } else if current_sequence[i % slice_size] != line[i] {
            return false;
        }
    }

    return true;
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let start = Instant::now();

    let grid: Vec<&[u8]> = contents
        .lines()
        .map(|l| l.trim_matches('?').as_bytes())
        .collect();

    let mut result1 = 0;
    for line in grid.iter() {
        let result = check_line(line);
        result1 += result;
    }

    let time1 = start.elapsed().as_nanos();
    let start = Instant::now();

    let joined: String = contents.lines().collect();
    let new_grid: &[u8] = joined.trim_matches('?').as_bytes();
    let result2 = check_line(new_grid);

    let time2 = start.elapsed().as_nanos();

    println!("Solution part 1: {}", result1);
    println!("Time part 1: {}", time1);
    println!("Solution part 2: {}", result2);
    println!("Time part 2: {}", time2);
}
