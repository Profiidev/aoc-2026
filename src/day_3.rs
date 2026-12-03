pub fn run(input: String) {
  let map = input
    .lines()
    .map(|line| line.trim().chars().map(|c| c == '#').collect::<Vec<bool>>())
    .collect::<Vec<Vec<bool>>>();

  let mut squares = 0;
  let mut squares_2 = 0;

  for i in 0..map.len() {
    for j in 0..map[i].len() {
      if !map[i][j] {
        continue;
      }

      for k in i + 1..map.len() {
        for l in 0..=j {
          if !map[k][l] {
            continue;
          }

          let dist_i = k - i;
          let dist_j = j - l;

          if i + dist_j < map.len()
            && j + dist_i < map[i].len()
            && k + dist_j < map.len()
            && l + dist_i < map[i].len()
            && map[i + dist_j][j + dist_i]
            && map[k + dist_j][l + dist_i]
          {
            squares_2 += 1;
          }
        }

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
  println!("Total squares found (2): {}", squares_2);
}
