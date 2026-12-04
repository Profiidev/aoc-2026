pub fn run(input: String) {
  let barcodes = input
    .lines()
    .map(|line| line.trim().to_string())
    .collect::<Vec<String>>();

  let mut instrcutions = 0;

  for barcode in barcodes {
    let pattern_length = solve_barcode(barcode);
    instrcutions += pattern_length;
  }

  let long_barcode = input
    .lines()
    .map(|line| line.trim().to_string())
    .collect::<Vec<String>>()
    .join("");

  let long_pattern_length = solve_barcode(long_barcode);

  println!("Instructions: {}", instrcutions);
  println!("Long pattern length: {}", long_pattern_length);
}

fn solve_barcode(barcode: String) -> usize {
  let to_search = barcode.trim_matches('?');

  if to_search.is_empty() {
    return 1;
  }

  'pattern_l: for i in 0..to_search.len() {
    let mut pattern = to_search[0..=i].to_string();

    for i in 0..pattern.len() {
      let pattern_char = pattern.chars().nth(i).unwrap();
      if pattern_char != '?' {
        continue;
      }

      let mut search_char = '?';
      let mut j = i;
      while search_char == '?' && j < to_search.len() {
        search_char = to_search.chars().nth(j).unwrap();
        j += pattern.len();
      }

      if search_char != '?' {
        pattern.replace_range(i..=i, &search_char.to_string());
      }
    }

    let rep = pattern
      .repeat(to_search.len() / pattern.len() + 1)
      .chars()
      .take(to_search.len())
      .collect::<String>();

    for (p, t) in rep.chars().zip(to_search.chars()) {
      if p != t && t != '?' {
        continue 'pattern_l;
      }
    }

    return pattern.len();
  }

  panic!("No pattern found for barcode: {}", barcode);
}
