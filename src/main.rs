use clap::Parser;

mod cli;
mod day_1;
mod day_10;
mod day_11;
mod day_12;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;
mod day_7;
mod day_8;
mod day_9;

fn main() {
  let cli = cli::Cli::parse();

  if !(1..=12).contains(&cli.day) {
    panic!("Day must be between 1 and 22");
  }

  let path = if cli.test {
    format!("./data/{}-test.txt", cli.day)
  } else {
    format!("./data/{}.txt", cli.day)
  };

  let input = std::fs::read_to_string(path).expect("Failed to read input file");

  match cli.day {
    1 => day_1::run(input),
    2 => day_2::run(input),
    3 => day_3::run(input),
    4 => day_4::run(input),
    5 => day_5::run(input),
    6 => day_6::run(input),
    7 => day_7::run(input),
    8 => day_8::run(input),
    9 => day_9::run(input),
    10 => day_10::run(input),
    11 => day_11::run(input),
    12 => day_12::run(input),
    day => panic!("Day {} is not implemented yet", day),
  }
}
