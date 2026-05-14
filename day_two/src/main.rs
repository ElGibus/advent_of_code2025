use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::{Context, Result};

fn is_invalid_part1(id: u64) -> bool {
    let str_id = id.to_string();
    let (part1, part2) = str_id.split_at(str_id.len() / 2);
    part1.eq(part2)
}

fn is_invalid_part2(id: u64) -> bool {
    let str_id = id.to_string().into_bytes();

    for chunk_size in 0..=str_id.len() / 2 {
        if str_id.len().is_multiple_of(chunk_size) {
            let chunks = str_id.chunks(chunk_size).collect::<Vec<&[u8]>>();

            // Chunks cannot be empty as we chose the size to be lower than str_id.len(). So unwrap
            // here is safe
            if chunks.iter().all(|c| c.eq(chunks.first().unwrap())) {
                return true;
            }
        }
    }

    false
}

fn main() -> Result<()> {
    let reader = BufReader::new(File::open("./inputs/day_two.txt").context("failed to open file")?);
    let file_content = reader
        .lines()
        .next()
        .context("file is empty")?
        .context("failed to read file")?;

    let mut invalid_ids_sum_part1 = 0u64;
    let mut invalid_ids_sum_part2 = 0u64;

    for range_str in file_content.split(",") {
        let (start, stop) = range_str
            .split_once("-")
            .with_context(|| format!("failed to parse range {range_str}"))?;

        let range = start
            .parse::<u64>()
            .with_context(|| format!("bad start range value: {start}"))?
            ..=stop
                .parse::<u64>()
                .with_context(|| format!("bad stop range value {stop}|"))?;

        for id in range {
            if is_invalid_part1(id) {
                invalid_ids_sum_part1 += id
            }
            if is_invalid_part2(id) {
                invalid_ids_sum_part2 += id
            }
        }
    }

    println!("part1: {invalid_ids_sum_part1}");
    println!("part2: {invalid_ids_sum_part2}");

    Ok(())
}
