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

  let char_at = |mut index: usize| -> char {
    while index >= seed.len() {
      let ref_index = index - seed.len();
      let step = (8 * ref_index + 1).isqrt().div_ceil(2);
      let offset = ref_index - ((step - 1) * step / 2);
      index = (step - 1) * 2 - offset;
    }

    seed.chars().nth(index).unwrap()
  };

  print!("Password 2: ");
  for i in 0..length {
    let index = start - 1 + i + 100000000000000;
    let c = char_at(index);
    print!("{}", c);
  }
  println!();
}
