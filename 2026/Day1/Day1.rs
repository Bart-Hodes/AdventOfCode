use std::fs;

fn main() {
    let mut numbers = vec![0i8; 1000];
    let mut top = [(0i8, 0usize); 3];
    let mut bottom = [(i8::MAX, 0usize); 3];

    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");

    for line in contents.lines() {
        let n: usize = line.parse().expect("test");
        numbers[n] += 1;
        let count = numbers[n];

        let mut already_in_top = false;
        for j in 1..3 {
            if top[j].1 == n {
                top[j].0 += 1;
                already_in_top = true;
            }
            top.sort();
        }

        if !already_in_top && count > top[0].0 {
            top[0] = (count, n);
            top.sort();
        }
    }

    for number in 0..numbers.len() {
        let count = numbers[number];

        if count == 0 {
            continue;
        }

        if count < bottom[2].0 {
            bottom[2] = (count, number);
            bottom.sort();
        }
    }

    println!("Solution part 1: {}", top[0].1 * top[1].1 * top[2].1);
    println!("Solution part 2: {}", bottom[0].1 * bottom[1].1 * bottom[2].1);
}
