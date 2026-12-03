pub fn run(input: String) {
  let map = input
    .lines()
    .map(|line| line.trim().chars().map(|c| c == '#').collect::<Vec<bool>>())
    .collect::<Vec<Vec<bool>>>();

  let mut squares = 0;

  for i in 0..map.len() {
    for j in 0..map[i].len() {
      if !map[i][j] {
        continue;
      }

      for k in i + 1..map.len() {
        if !map[k][j] {
          continue;
        }

        let dist = k - i;

        if j + dist < map[i].len() && map[i][j + dist] && map[k][j + dist] {
          squares += 1;
        }
      }
    }
  }

  println!("Total squares found: {}", squares);
}
