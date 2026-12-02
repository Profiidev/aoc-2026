use std::collections::HashMap;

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

  let mut current_index = 0;
  let mut distance = 0;

  let mut instructions: HashMap<char, usize> = HashMap::new();
  for instruction in input.trim().chars() {
    instructions
      .entry(instruction)
      .and_modify(|count| *count += 1)
      .or_insert(1);
  }

  while !instructions.is_empty() {
    let mut index = current_index;
    loop {
      if let Some(count) = instructions.get_mut(&COLORS[index]) {
        *count -= 1;
        if *count == 0 {
          instructions.remove(&COLORS[index]);
        }

        if index > current_index {
          distance += index - current_index;
        } else {
          distance += COLORS.len() - current_index + index;
        }
        current_index = index;

        break;
      } else {
        index = (index as isize - 1).rem_euclid(COLORS.len() as isize) as usize;
      }
    }
  }

  println!("Distance: {}", distance);
}
