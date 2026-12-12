use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
  Wall,
  Empty,
}

#[derive(Debug, Clone)]
struct Room {
  name: char,
  recursive: Vec<Vec<char>>,
  mundane: Vec<Vec<Tile>>,
}

pub fn run(input: String) {
  let mut rooms: HashMap<char, Room> = HashMap::new();

  for raw_room in input.trim().split("\n\n\n") {
    let parts = raw_room.split("\n\n").collect::<Vec<&str>>();
    let name = parts[0]
      .strip_prefix("Room \"")
      .unwrap()
      .chars()
      .next()
      .unwrap();

    let mut recursive: Vec<Vec<char>> = Vec::new();
    for line in parts[1].lines() {
      recursive.push(line.trim().chars().collect());
    }

    let mut mundane: Vec<Vec<Tile>> = Vec::new();
    for line in parts[2].lines() {
      mundane.push(
        line
          .trim()
          .chars()
          .map(|c| match c {
            '#' => Tile::Wall,
            '.' => Tile::Empty,
            _ => panic!("Unknown tile"),
          })
          .collect(),
      );
    }

    rooms.insert(
      name,
      Room {
        name,
        recursive,
        mundane,
      },
    );
  }

  let n = rooms[&'T'].recursive.len() as i64;
  let mut cache = HashMap::new();
  // Template T plus 8 expansions = 9 template levels, then level 0 is mundane.
  let steps = solve(
    &rooms[&'T'],
    side(Dir::Left, n),
    side(Dir::Right, n),
    9,
    &rooms,
    &mut cache,
  )
  .expect("No path through workshop");
  println!("Part 1: {}", steps);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Dir {
  Up,
  Down,
  Left,
  Right,
}

impl Dir {
  fn inverse(self) -> Dir {
    match self {
      Dir::Up => Dir::Down,
      Dir::Down => Dir::Up,
      Dir::Left => Dir::Right,
      Dir::Right => Dir::Left,
    }
  }

  fn delta(self) -> (i64, i64) {
    match self {
      Dir::Up => (-1, 0),
      Dir::Down => (1, 0),
      Dir::Left => (0, -1),
      Dir::Right => (0, 1),
    }
  }
}

/// Side `dir` of cell (row, col).
type Pos = (Dir, i64, i64);
type Cache = HashMap<(char, Pos, Pos, u32), Option<u64>>;

/// Door position on side `dir` of an n x n room (doors sit in the middle of each wall).
fn side(dir: Dir, n: i64) -> Pos {
  let mid = n / 2;
  match dir {
    Dir::Up => (dir, 0, mid),
    Dir::Down => (dir, n - 1, mid),
    Dir::Left => (dir, mid, 0),
    Dir::Right => (dir, mid, n - 1),
  }
}

/// Fewest steps through `room` at `level` from door `from` to door `to`; None if unreachable.
fn solve(
  room: &Room,
  mut from: Pos,
  mut to: Pos,
  level: u32,
  rooms: &HashMap<char, Room>,
  cache: &mut Cache,
) -> Option<u64> {
  // Moving is symmetric, canonize the key.
  if from.0 > to.0 {
    (from, to) = (to, from);
  }
  let key = (room.name, from, to, level);
  if let Some(&res) = cache.get(&key) {
    return res;
  }

  let n = room.recursive.len() as i64;
  let mut seen = HashSet::new();
  let mut queue = BinaryHeap::new();
  queue.push(Reverse((0u64, from)));
  let mut res = None;

  while let Some(Reverse((dist, pos))) = queue.pop() {
    if !seen.insert(pos) {
      continue;
    }
    if pos == to {
      res = Some(dist);
      break;
    }

    for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
      let (pd, r, c) = pos;
      let new_pos = if pd == dir {
        let (dr, dc) = dir.delta();
        (dir.inverse(), r + dr, c + dc)
      } else {
        (dir, r, c)
      };
      let (_, nr, nc) = new_pos;
      if nr < 0 || nc < 0 || nr >= n || nc >= n {
        continue;
      }

      let moved = (nr, nc) != (r, c);
      let cost = if level == 0 {
        if room.mundane[nr as usize][nc as usize] == Tile::Wall {
          None
        } else {
          Some(moved as u64)
        }
      } else if moved {
        Some(1)
      } else {
        // Crossing a cell means crossing the child room one level down.
        let child = &rooms[&room.recursive[r as usize][c as usize]];
        solve(child, side(pd, n), side(dir, n), level - 1, rooms, cache)
      };

      if let Some(cost) = cost {
        queue.push(Reverse((dist + cost, new_pos)));
      }
    }
  }

  cache.insert(key, res);
  res
}
