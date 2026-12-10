enum Cell {
  Robot,
  Empty,
  Goal,
  Wall,
}

pub fn run(input: String) {
  let mut maps: Vec<Vec<Vec<Cell>>> = Vec::new();

  for raw_map in input.split("\n\n") {
    let mut map: Vec<Vec<Cell>> = Vec::new();

    for line in raw_map.lines() {
      let mut row: Vec<Cell> = Vec::new();

      for c in line.chars() {
        let cell = match c {
          '@' => Cell::Robot,
          '.' => Cell::Empty,
          'S' => Cell::Goal,
          '#' => Cell::Wall,
          _ => panic!("Invalid character in map"),
        };

        row.push(cell);
      }

      map.push(row);
    }

    maps.push(map);
  }

  let mut result = 1;
  for map in maps {
    let mut sum = 0;
    for (x, row) in map.iter().enumerate() {
      for (y, cell) in row.iter().enumerate() {
        if let Cell::Robot = cell {
          if let Some(dist) = dist_next_goal(&map, (x, y)) {
            sum += dist;
          } else {
            panic!("No path to goal from ({}, {})", x, y);
          }
        }
      }
    }
    result *= sum;
  }

  println!("Result: {}", result);
}

fn dist_next_goal(map: &[Vec<Cell>], start: (usize, usize)) -> Option<usize> {
  let mut visited = vec![vec![false; map[0].len()]; map.len()];
  let mut queue = std::collections::VecDeque::new();
  queue.push_back((start, 0));
  visited[start.0][start.1] = true;

  while let Some(((x, y), dist)) = queue.pop_front() {
    if let Cell::Goal = map[x][y] {
      return Some(dist);
    }

    for (dx, dy) in &[(0, 1), (1, 0), (0, -1), (-1, 0)] {
      let new_x = x as isize + dx;
      let new_y = y as isize + dy;

      if new_x >= 0 && new_x < map.len() as isize && new_y >= 0 && new_y < map[0].len() as isize {
        let new_x = new_x as usize;
        let new_y = new_y as usize;

        if !visited[new_x][new_y] {
          match map[new_x][new_y] {
            Cell::Wall => {}
            _ => {
              visited[new_x][new_y] = true;
              queue.push_back(((new_x, new_y), dist + 1));
            }
          }
        }
      }
    }
  }

  None
}
