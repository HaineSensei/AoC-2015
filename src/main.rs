mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;
mod day18;
mod day19;
mod day20;
mod day21;
mod day22;
mod day23;
mod day24;
mod day25;
mod shared;

use std::io::{self, IsTerminal, Write};
use std::panic;

use shared::Real;

/// Every solution as `(day, part, solve)`. Unwritten parts are `todo!()` stubs.
const SOLUTIONS: &[(u8, char, fn())] = &[
    (1, 'a', day01::a::solve::<Real>),
    (1, 'b', day01::b::solve::<Real>),
    (2, 'a', day02::a::solve::<Real>),
    (2, 'b', day02::b::solve::<Real>),
    (3, 'a', day03::a::solve::<Real>),
    (3, 'b', day03::b::solve::<Real>),
    (4, 'a', day04::a::solve::<Real>),
    (4, 'b', day04::b::solve::<Real>),
    (5, 'a', day05::a::solve::<Real>),
    (5, 'b', day05::b::solve::<Real>),
    (6, 'a', day06::a::solve::<Real>),
    (6, 'b', day06::b::solve::<Real>),
    (7, 'a', day07::a::solve::<Real>),
    (7, 'b', day07::b::solve::<Real>),
    (8, 'a', day08::a::solve::<Real>),
    (8, 'b', day08::b::solve::<Real>),
    (9, 'a', day09::a::solve::<Real>),
    (9, 'b', day09::b::solve::<Real>),
    (10, 'a', day10::a::solve::<Real>),
    (10, 'b', day10::b::solve::<Real>),
    (11, 'a', day11::a::solve::<Real>),
    (11, 'b', day11::b::solve::<Real>),
    (12, 'a', day12::a::solve::<Real>),
    (12, 'b', day12::b::solve::<Real>),
    (13, 'a', day13::a::solve::<Real>),
    (13, 'b', day13::b::solve::<Real>),
    (14, 'a', day14::a::solve::<Real>),
    (14, 'b', day14::b::solve::<Real>),
    (15, 'a', day15::a::solve::<Real>),
    (15, 'b', day15::b::solve::<Real>),
    (16, 'a', day16::a::solve::<Real>),
    (16, 'b', day16::b::solve::<Real>),
    (17, 'a', day17::a::solve::<Real>),
    (17, 'b', day17::b::solve::<Real>),
    (18, 'a', day18::a::solve::<Real>),
    (18, 'b', day18::b::solve::<Real>),
    (19, 'a', day19::a::solve::<Real>),
    (19, 'b', day19::b::solve::<Real>),
    (20, 'a', day20::a::solve::<Real>),
    (20, 'b', day20::b::solve::<Real>),
    (21, 'a', day21::a::solve::<Real>),
    (21, 'b', day21::b::solve::<Real>),
    (22, 'a', day22::a::solve::<Real>),
    (22, 'b', day22::b::solve::<Real>),
    (23, 'a', day23::a::solve::<Real>),
    (23, 'b', day23::b::solve::<Real>),
    (24, 'a', day24::a::solve::<Real>),
    (24, 'b', day24::b::solve::<Real>),
    (25, 'a', day25::a::solve::<Real>),
];

/// Reads selections like `1a`, `7 b` or `25` (both parts) from stdin, one per line, until EOF or `q`.
fn main() {
    let interactive = io::stdin().is_terminal();
    if interactive {
        eprintln!("enter a day and optional part (e.g. 1a, 7 b, 12); q or Ctrl-D to quit");
    }

    let mut lines = io::stdin().lines();
    loop {
        if interactive {
            eprint!("> ");
            let _ = io::stderr().flush();
        }
        let Some(Ok(line)) = lines.next() else { break };
        let line = line.trim();
        match line {
            "" => continue,
            "q" | "quit" => break,
            _ => {}
        }

        let Some((day, part)) = parse_selection(line) else {
            eprintln!("can't parse {line:?}; expected a day 1-25 and optional part a or b, e.g. 1a");
            continue;
        };

        let mut ran = false;
        for &(d, p, solve) in SOLUTIONS {
            if d == day && part.is_none_or(|part| part == p) {
                println!("day {d:02}{p}:");
                // A panicking part (e.g. a `todo!()` stub) shouldn't end the session.
                let _ = panic::catch_unwind(solve);
                ran = true;
            }
        }
        if !ran {
            eprintln!("no solution for day {day}{}", part.map_or(String::new(), String::from));
        }
    }
}

/// Parses `<day>[ ][a|b]`, e.g. `1a`, `01 b` or `25`.
fn parse_selection(s: &str) -> Option<(u8, Option<char>)> {
    let (day, part) = match s.strip_suffix(['a', 'b']) {
        Some(day) => (day.trim_end(), s.chars().last()),
        None => (s, None),
    };
    Some((day.parse().ok()?, part))
}
