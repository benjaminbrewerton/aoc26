mod day3;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use day3::day3;

fn input_path(day_file: &str) -> PathBuf {
    let repo_root = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .unwrap();
    let raw_input_path = String::from_utf8_lossy(&repo_root.stdout).into_owned();
    let input_path = raw_input_path.trim();
    println!("Reading inputs from {}", input_path);
    PathBuf::from(input_path)
        .join("inputs")
        .join(format!("{}.txt", day_file))
}

fn main() {
    let input = fs::read_to_string(input_path("day3_test")).unwrap();
    day3(&input);
}
