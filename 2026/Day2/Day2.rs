use std::fs;
use std::time::Instant;

fn map_char_to_num(character: char) -> usize {
    match character {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color: {}", character),
    }
}

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let start = Instant::now();

    let mut position: usize = 0;
    let mut last: usize = 0;

    for character in contents.trim().chars() {
        let num = map_char_to_num(character);
        position += (num + 5 - last) % 6 + 1;
        last = num;
    }

    let time1 = start.elapsed().as_nanos();
    let start = Instant::now();

    let mut answer = 6 * contents.trim().len();

    for (i, color) in "oygbv".chars().enumerate() {
        if contents.trim().contains(color) {
            answer -= 5 - i;
            break;
        }
    }

    let time2 = start.elapsed().as_nanos();

    println!("Solution part 1: {}", position);
    println!("Solution part 2: {}", answer);
    println!("Time part 1: {}", time1);
    println!("Time part 2: {}", time2);
}
