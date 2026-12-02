use std::fs;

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

    let mut position: usize = 0;
    let mut last: usize = 0;

    for character in contents.trim().chars() {
        let num = map_char_to_num(character);
        position += (num + 5 - last) % 6 + 1;
        last = num;
    }

    println!("Answer Part 1 {}", position);
}
