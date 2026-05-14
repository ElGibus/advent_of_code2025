use anyhow::{Result, bail};
use std::{
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::Context;

enum Direction {
    Left,
    Right,
}

struct Rotation {
    direction: Direction,
    distance: u64,
}

impl TryFrom<&str> for Rotation {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        let (direction, distance) = value
            .split_at_checked(1)
            .with_context(|| format!("bad value {value}"))?;

        Ok(Self {
            direction: match direction {
                "R" => Direction::Right,
                "L" => Direction::Left,
                _ => bail!("bad direction {direction}"),
            },
            distance: distance
                .parse::<u64>()
                .context(format!("invalid distance {distance}"))?,
        })
    }
}

struct Position(u8);

impl Position {
    /// Compute the rotation and returns the number of times we hovered 0 without stopping on it
    fn do_rotation(&mut self, rotation: &Rotation) -> u64 {
        let mut zero_counter = rotation.distance / 100;
        let effective_distance = (rotation.distance % 100) as u8;

        zero_counter += match rotation.direction {
            Direction::Right => {
                let new_position = (self.0 + effective_distance) % 100;
                let zero_increment =
                    match new_position.ne(&0) && effective_distance > (100 - self.0) {
                        true => 1,
                        false => 0,
                    };

                self.0 = new_position;
                zero_increment
            }
            Direction::Left => {
                let zero_increment = match self.0.ne(&0) && effective_distance > self.0 {
                    true => 1,
                    false => 0,
                };

                self.0 = (self.0 + 100 - effective_distance) % 100;
                zero_increment
            }
        };
        zero_counter
    }
}
fn process_line(position: &mut Position, line: usize, s: &str) -> Result<u64> {
    // Compute rotation
    let rotation =
        Rotation::try_from(s).with_context(|| format!("failed to parse line {}", line + 1))?;

    Ok(position.do_rotation(&rotation))
}

fn main() -> Result<()> {
    let mut position = Position(50);
    let mut pointing_zero_counter = 0u64;
    let mut hovering_zero_counter = 0u64;
    let reader =
        BufReader::new(File::open("./inputs/day_one.txt").context("input file not found")?);

    for (line, s) in reader.lines().enumerate() {
        let rotation_str = s.with_context(|| format!("failed to read line {}", line + 1))?;

        hovering_zero_counter += process_line(&mut position, line, rotation_str.as_str())?;

        // Check if 0
        if position.0.eq(&0) {
            pointing_zero_counter += 1;
        }
    }
    println!("Part 1: password: {pointing_zero_counter}");
    println!(
        "Part 2: password: {}",
        pointing_zero_counter + hovering_zero_counter
    );
    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{Position, Rotation};

    #[test]
    fn test_rotation1() {
        let mut position = Position(11);
        let rotation = Rotation::try_from("R8").unwrap();

        position.do_rotation(&rotation);

        assert_eq!(position.0, 19);
    }

    #[test]
    fn test_rotation2() {
        let mut position = Position(0);
        let rotation = Rotation::try_from("L1").unwrap();

        position.do_rotation(&rotation);

        assert_eq!(position.0, 99);
    }

    #[test]
    fn test_rotation3() {
        let mut position = Position(99);
        let rotation = Rotation::try_from("R1").unwrap();

        position.do_rotation(&rotation);

        assert_eq!(position.0, 0);
    }

    #[test]
    fn test_rotation4() {
        let mut position = Position(5);
        let rotation = Rotation::try_from("L10").unwrap();

        position.do_rotation(&rotation);

        assert_eq!(position.0, 95);
    }
}
