#![allow(unused)]
use std::cmp;
use std::collections::HashMap;
use std::io::{self, Read};

pub fn run() -> Result<u32, io::Error> {
    let mut input = parse_input()?;

    let mut chars: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut current_char1 = 'r';

    let mut res1: u32 = 0;

    for c in &input {
        if chars[&current_char1] >= chars[&c] {
            res1 += (chars[&'v'] - chars[&current_char1] + 1) + chars[&c] - chars[&'r'];
        } else {
            res1 += chars[&c] - chars[&current_char1];
        }

        current_char1 = *c;
    }

    chars.insert('r', 6);

    input.sort_by(|c1, c2| chars[&c2].cmp(&chars[&c1]));

    chars.insert('r', 0);

    let mut current_char2 = 'r';
    let mut res2 = 0;

    println!("{input:?}");

    for c in input {
        if c == current_char2 {
            res2 += 6;
        } else {
            if chars[&current_char2] >= chars[&c] {
                res2 += (chars[&'v'] - chars[&current_char2] + 1) + chars[&c] - chars[&'r'];
            } else {
                res2 += chars[&c] - chars[&current_char2];
            }
            current_char2 = c;
        }
    }
    Ok(res2)
}

fn parse_input() -> Result<Vec<char>, io::Error> {
    let mut buffer = String::new();

    io::stdin().read_to_string(&mut buffer);

    Ok(buffer.trim().chars().collect())
}
