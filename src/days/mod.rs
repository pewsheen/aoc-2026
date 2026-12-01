use std::fmt::Display;
use std::time::Instant;

pub mod day01;

pub fn run(day: u8, input: &str) -> Result<(), String> {
    match day {
        1 => run_day(input, day01::part1, day01::part2),
        _ => return Err(format!("Day {day:02} is not implemented yet.")),
    }
    Ok(())
}

fn run_day<T1: Display, T2: Display>(
    input: &str,
    part1: fn(&str) -> T1,
    part2: fn(&str) -> T2,
) {
    let start = Instant::now();
    let ans1 = part1(input);
    let elapsed1 = start.elapsed();
    println!("Part 1: {ans1} ({elapsed1:?})");

    let start = Instant::now();
    let ans2 = part2(input);
    let elapsed2 = start.elapsed();
    println!("Part 2: {ans2} ({elapsed2:?})");
}
