#![allow(unused)]
use std::cmp::Reverse;
use std::collections::HashMap;
use std::io;

pub fn run() -> io::Result<()> {
    let count = parse_input()?;

    let mut most_freq: Vec<(isize, usize)> = count.into_iter().collect();

    most_freq.sort_by_key(|pair| Reverse(pair.1));

    let res = most_freq.iter().take(3).fold(1, |acc, e| acc * e.0);

    println!("{res}");

    let res2 = most_freq.iter().rev().take(3).fold(1, |acc, e| acc * e.0);

    println!("{res2}");

    Ok(())
}

fn parse_input() -> io::Result<HashMap<isize, usize>> {
    let mut count: HashMap<isize, usize> = HashMap::new();
    io::stdin().lines().for_each(|line| {
        let num = line.unwrap();
        let id: isize = num.trim().parse().unwrap();
        count.entry(id).and_modify(|count| *count += 1).or_insert(1);
    });

    Ok(count)
}
