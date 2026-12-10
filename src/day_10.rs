use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

enum Cell {
  Robot,
  Empty,
  Goal,
  Wall,
}

const DIRS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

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
  for map in &maps {
    let mut sum = 0;
    for (x, row) in map.iter().enumerate() {
      for (y, cell) in row.iter().enumerate() {
        if let Cell::Robot = cell {
          if let Some(dist) = dist_next_goal(map, (x, y)) {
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

  let mut result_2 = 1usize;
  for map in &maps {
    result_2 *= min_broadcast_steps(map);
  }

  println!("Result 2: {}", result_2);
}

fn min_broadcast_steps(map: &[Vec<Cell>]) -> usize {
  let mut starts = Vec::new();
  let mut goals = Vec::new();

  for (x, row) in map.iter().enumerate() {
    for (y, cell) in row.iter().enumerate() {
      match cell {
        Cell::Robot => starts.push((x, y)),
        Cell::Goal => goals.push((x, y)),
        _ => {}
      }
    }
  }

  let dists = dists_to_goals(map, &goals);

  let mut seen: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();
  seen.insert(starts.clone(), 0);

  let mut heap = BinaryHeap::new();
  let start_h = max_dist(&starts, &dists);
  heap.push((Reverse((start_h, 0usize)), starts));

  while let Some((Reverse((max_step, step)), positions)) = heap.pop() {
    if max_step == step {
      return max_step;
    }

    if seen[&positions] < step {
      continue;
    }

    for &(dx, dy) in &DIRS {
      let next: Vec<(usize, usize)> = positions
        .iter()
        .map(|&(x, y)| {
          let new_x = x as isize + dx;
          let new_y = y as isize + dy;

          if new_x >= 0 && new_x < map.len() as isize && new_y >= 0 && new_y < map[0].len() as isize
          {
            let nx = new_x as usize;
            let ny = new_y as usize;
            if !matches!(map[nx][ny], Cell::Wall) {
              return (nx, ny);
            }
          }
          (x, y)
        })
        .collect();

      let next_step = step + 1;
      if seen.get(&next).is_none_or(|&v| v > next_step) {
        seen.insert(next.clone(), next_step);
        let h = max_dist(&next, &dists);
        heap.push((Reverse((next_step + h, next_step)), next));
      }
    }
  }

  panic!("No broadcast solution found");
}

fn max_dist(positions: &[(usize, usize)], dists: &[Vec<usize>]) -> usize {
  positions
    .iter()
    .map(|&(x, y)| dists[x][y])
    .max()
    .unwrap_or(0)
}

fn dists_to_goals(map: &[Vec<Cell>], goals: &[(usize, usize)]) -> Vec<Vec<usize>> {
  let mut dists = vec![vec![usize::MAX; map[0].len()]; map.len()];
  let mut queue = VecDeque::new();

  for &(x, y) in goals {
    dists[x][y] = 0;
    queue.push_back((x, y));
  }

  while let Some((x, y)) = queue.pop_front() {
    let dist = dists[x][y];

    for &(dx, dy) in &DIRS {
      let new_x = x as isize + dx;
      let new_y = y as isize + dy;

      if new_x >= 0 && new_x < map.len() as isize && new_y >= 0 && new_y < map[0].len() as isize {
        let nx = new_x as usize;
        let ny = new_y as usize;

        if !matches!(map[nx][ny], Cell::Wall) && dists[nx][ny] == usize::MAX {
          dists[nx][ny] = dist + 1;
          queue.push_back((nx, ny));
        }
      }
    }
  }

  dists
}

fn dist_next_goal(map: &[Vec<Cell>], start: (usize, usize)) -> Option<usize> {
  let mut visited = vec![vec![false; map[0].len()]; map.len()];
  let mut queue = VecDeque::new();
  queue.push_back((start, 0));
  visited[start.0][start.1] = true;

  while let Some(((x, y), dist)) = queue.pop_front() {
    if let Cell::Goal = map[x][y] {
      return Some(dist);
    }

    for &(dx, dy) in &DIRS {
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
