const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(input: String) {
  let instructions = input.trim().chars();

  let mut current_index = 0;
  let mut distance = 0;

  for instruction in instructions {
    let next_index = COLORS
      .iter()
      .position(|&c| c == instruction)
      .expect("Invalid color");

    if next_index > current_index {
      distance += next_index - current_index;
    } else {
      distance += COLORS.len() - current_index + next_index;
    }
    current_index = next_index;
  }

  println!("Distance: {}", distance);
}
