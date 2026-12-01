use std::collections::HashMap;

pub fn run(input: String) {
  let lines = input
    .lines()
    .flat_map(|line| line.trim().parse())
    .collect::<Vec<u32>>();

  let mut count = HashMap::new();

  for line in lines {
    *count.entry(line).or_insert(0) += 1;
  }

  let mut tuples = count
    .iter()
    .map(|(k, v)| (*k, *v))
    .collect::<Vec<(u32, u32)>>();

  tuples.sort_unstable_by_key(|(_, k)| *k);

  let top_3 = tuples
    .iter()
    .rev()
    .take(3)
    .map(|(v, _)| *v)
    .product::<u32>();

  let low_3 = tuples.iter().take(3).map(|(v, _)| *v).product::<u32>();

  println!("Top 3: {top_3}");
  println!("Low 3: {low_3}");
}
