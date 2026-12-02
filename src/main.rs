#![allow(unused)]
pub mod day1;
pub mod day2;

use std::io;

fn main() -> io::Result<()>{
    // day1::run()?;
    println!("{}", day2::run()?);

    Ok(())
}
