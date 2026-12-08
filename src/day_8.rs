pub fn run(input: String) {
  let seed = input
    .lines()
    .next()
    .unwrap()
    .trim()
    .strip_prefix("Seed: ")
    .unwrap();

  let start = input
    .lines()
    .nth(1)
    .unwrap()
    .trim()
    .strip_prefix("Password start: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();

  let length = input
    .lines()
    .nth(2)
    .unwrap()
    .trim()
    .strip_prefix("Password length: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();

  let mut current = seed.to_string();
  let mut step = 1;
  while current.len() < start + length {
    let to_add = current[step - 1..step * 2 - 1]
      .chars()
      .rev()
      .collect::<String>();
    current.push_str(&to_add);

    step += 1;
  }

  let password = &current[start - 1..start + length - 1];
  println!("Password: {}", password);
}
