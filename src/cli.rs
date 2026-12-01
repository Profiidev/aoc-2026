use clap::Parser;

#[derive(Parser)]
pub struct Cli {
  #[arg(required = true)]
  pub day: u8,
}
