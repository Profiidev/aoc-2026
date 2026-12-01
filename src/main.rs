use clap::Parser;

mod cli;
mod day_1;

fn main() {
  let day = cli::Cli::parse().day;

  if !(1..=12).contains(&day) {
    panic!("Day must be between 1 and 22");
  }

  let input =
    std::fs::read_to_string(format!("./data/{}.txt", day)).expect("Failed to read input file");

  match day {
    1 => day_1::run(input),
    _ => panic!("Day {} is not implemented yet", day),
  }
}
