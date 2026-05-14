use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::{Context, Error, Result, ensure};

struct Bank(Vec<u8>);

impl TryFrom<&str> for Bank {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(
            value
                .as_bytes()
                .iter()
                .map(|c| {
                    let joltage = c.checked_rem(48).context("bad bank format")?;
                    ensure!(joltage < 10);
                    Ok(joltage)
                })
                .collect::<Result<Vec<_>>>()?,
        ))
    }
}

fn get_index_max(slice: &[u8]) -> usize {
    slice
        .iter()
        .enumerate()
        .fold(0, |max_index, (curr_index, candidate)| {
            match *candidate > slice[max_index] {
                true => curr_index,
                false => max_index,
            }
        })
}

impl Bank {
    fn get_largest_joltage(&self, battery_count: usize) -> u64 {
        let mut joltage_digits = vec![0u8; battery_count];

        let mut last_assign_battery_index = 1;

        for (digit_index, digit) in joltage_digits.iter_mut().enumerate() {
            let candidates = self
                .0
                .get(last_assign_battery_index - 1..self.0.len() - battery_count + digit_index + 1)
                .unwrap();

            let candidate_index = get_index_max(candidates);
            *digit = candidates[candidate_index];
            last_assign_battery_index += candidate_index + 1
        }

        joltage_digits
            .iter()
            .fold(0, |sum, digit| sum * 10 + *digit as u64)
    }
}

fn main() -> Result<()> {
    let reader =
        BufReader::new(File::open("./inputs/day_three.txt").context("failed to open file")?);

    let mut joltage_part1 = 0u64;
    let mut joltage_part2 = 0u64;

    for line in reader.lines() {
        let bank = Bank::try_from(line.context("failed to read line")?.as_str())
            .context("failed to build bank")?;

        joltage_part1 += bank.get_largest_joltage(2);
        joltage_part2 += bank.get_largest_joltage(12);
    }

    println!("part1: {joltage_part1}");
    println!("part2: {joltage_part2}");

    Ok(())
}
