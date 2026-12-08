use anyhow::{Context, Ok, Result};
use inquire::CustomType;
use itertools::Itertools;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
struct Entry {
    size: [u8; 3],
    amount: u8,
}

impl FromStr for Entry {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [d1, d2, d3, amt] = s
            .split_whitespace()
            .collect_array()
            .context("Dimensions and amount should be separated by spaces")?;

        Ok(Self {
            size: [d1.parse()?, d2.parse()?, d3.parse()?],
            amount: amt.parse()?,
        })
    }
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [d1, d2, d3] = self.size;
        write!(f, "{d1}x{d2}x{d3} (amt {})", self.amount)
    }
}

fn prompt_entry_skippable() -> Result<Option<Entry>, inquire::InquireError> {
    CustomType::new("Enter a box size")
        .with_help_message("press ESC to stop")
        .prompt_skippable()
}

fn prompt_floor(title: &str) -> Result<Vec<Entry>> {
    println!("Enter {title} box sizes and amounts");
    let mut entries: Vec<Entry> = Vec::new();

    while let Some(entry) = prompt_entry_skippable()? {
        if entries.iter().any(|x| x.size == entry.size) {
            let [d1, d2, d3] = entry.size;
            eprintln!("Already counted box size {d1}x{d2}x{d3}\"");
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn main() -> Result<()> {
    println!("Usage: '5 5 3 15' becomes a 5x5x3 box with a count of 15.\n");

    let upstairs = prompt_floor("upstairs")?;
    println!();
    let downstairs = prompt_floor("downstairs")?;

    let mut total = upstairs;
    for e in total.iter_mut() {
        for e2 in downstairs.iter().filter(|x| x.size == e.size) {
            e.amount += e2.amount;
        }
    }

    println!("Final amounts:");
    for e in &total {
        println!("{e}");
    }

    Ok(())
}
