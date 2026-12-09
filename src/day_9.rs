#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
  Broken,
  Damaged,
  Horizontal,
  Vertical,
  BottomLeft,
  BottomRight,
  TopLeft,
  TopRight,
}

const PIPES: [Trace; 6] = [
  Trace::Vertical,
  Trace::Horizontal,
  Trace::BottomRight,
  Trace::BottomLeft,
  Trace::TopRight,
  Trace::TopLeft,
];

impl Trace {
  fn connections(self) -> [bool; 4] {
    // [top, bottom, left, right]
    match self {
      Trace::Vertical => [true, true, false, false],
      Trace::Horizontal => [false, false, true, true],
      Trace::BottomRight => [false, true, false, true],
      Trace::BottomLeft => [false, true, true, false],
      Trace::TopRight => [true, false, false, true],
      Trace::TopLeft => [true, false, true, false],
      Trace::Broken | Trace::Damaged => [false, false, false, false],
    }
  }
}

fn is_compatible(grid: &[Vec<Trace>], y: usize, x: usize, trace: Trace) -> bool {
  let c = trace.connections();
  let dirs: [(isize, isize, usize, usize); 4] = [
    (-1, 0, 0, 1), // top <-> bottom
    (1, 0, 1, 0),  // bottom <-> top
    (0, -1, 2, 3), // left <-> right
    (0, 1, 3, 2),  // right <-> left
  ];

  for (dy, dx, dir, opp) in dirs {
    let ny = y as isize + dy;
    let nx = x as isize + dx;
    let neighbor = if ny >= 0
      && (ny as usize) < grid.len()
      && nx >= 0
      && (nx as usize) < grid[0].len()
    {
      grid[ny as usize][nx as usize]
    } else {
      Trace::Broken
    };

    if neighbor != Trace::Damaged && c[dir] != neighbor.connections()[opp] {
      return false;
    }
  }
  true
}

fn loop_len(grid: &[Vec<Trace>], sy: usize, sx: usize) -> usize {
  let (mut y, mut x) = (sy, sx);
  let mut from: Option<usize> = None;
  let mut count = 0;

  loop {
    let cell = grid[y][x];
    if matches!(cell, Trace::Damaged | Trace::Broken) {
      return 0;
    }
    count += 1;

    let c = cell.connections();
    let dir = (0..4).find(|&d| c[d] && Some(d) != from).unwrap();
    match dir {
      0 => {
        y -= 1;
        from = Some(1);
      }
      1 => {
        y += 1;
        from = Some(0);
      }
      2 => {
        x -= 1;
        from = Some(3);
      }
      3 => {
        x += 1;
        from = Some(2);
      }
      _ => unreachable!(),
    }

    if (y, x) == (sy, sx) {
      return count;
    }
  }
}

fn complete(grid: &mut [Vec<Trace>], total_cells: usize) -> bool {
  let Some((y, x)) = (0..grid.len())
    .flat_map(|y| (0..grid[y].len()).map(move |x| (y, x)))
    .find(|&(y, x)| grid[y][x] == Trace::Damaged)
  else {
    return false;
  };

  for pipe in PIPES {
    if is_compatible(grid, y, x, pipe) {
      grid[y][x] = pipe;
      let len = loop_len(grid, y, x);
      if len == total_cells {
        return true;
      }
      if len == 0 && complete(grid, total_cells) {
        return true;
      }
      grid[y][x] = Trace::Damaged;
    }
  }
  false
}

pub fn run(input: String) {
  let mut grid: Vec<Vec<Trace>> = vec![];

  for line in input.trim().lines() {
    let mut row: Vec<Trace> = vec![];
    for c in line.chars() {
      let trace = match c {
        '#' => Trace::Broken,
        '.' => Trace::Damaged,
        '-' => Trace::Horizontal,
        '|' => Trace::Vertical,
        '7' => Trace::BottomLeft,
        'F' => Trace::BottomRight,
        'J' => Trace::TopLeft,
        'L' => Trace::TopRight,
        _ => panic!("Unknown character: {}", c),
      };
      row.push(trace);
    }
    grid.push(row);
  }

  let mut updated = true;
  while updated {
    updated = false;

    for y in 0..grid.len() {
      for x in 0..grid[y].len() {
        let trace = &grid[y][x];
        if trace != &Trace::Damaged {
          continue;
        }

        let top_connects = if y > 0 {
          let top_trace = &grid[y - 1][x];

          if matches!(
            top_trace,
            Trace::Vertical | Trace::BottomLeft | Trace::BottomRight
          ) {
            Some(true)
          } else if matches!(
            top_trace,
            Trace::Horizontal | Trace::TopLeft | Trace::TopRight | Trace::Broken
          ) {
            Some(false)
          } else {
            None
          }
        } else {
          Some(false)
        };
        let bottom_connects = if y < grid.len() - 1 {
          let bottom_trace = &grid[y + 1][x];

          if matches!(
            bottom_trace,
            Trace::Vertical | Trace::TopLeft | Trace::TopRight
          ) {
            Some(true)
          } else if matches!(
            bottom_trace,
            Trace::Horizontal | Trace::BottomLeft | Trace::BottomRight | Trace::Broken
          ) {
            Some(false)
          } else {
            None
          }
        } else {
          Some(false)
        };
        let left_connects = if x > 0 {
          let left_trace = &grid[y][x - 1];

          if matches!(
            left_trace,
            Trace::Horizontal | Trace::TopRight | Trace::BottomRight
          ) {
            Some(true)
          } else if matches!(
            left_trace,
            Trace::Vertical | Trace::TopLeft | Trace::BottomLeft | Trace::Broken
          ) {
            Some(false)
          } else {
            None
          }
        } else {
          Some(false)
        };
        let right_connects = if x < grid[y].len() - 1 {
          let right_trace = &grid[y][x + 1];

          if matches!(
            right_trace,
            Trace::Horizontal | Trace::TopLeft | Trace::BottomLeft
          ) {
            Some(true)
          } else if matches!(
            right_trace,
            Trace::Vertical | Trace::TopRight | Trace::BottomRight | Trace::Broken
          ) {
            Some(false)
          } else {
            None
          }
        } else {
          Some(false)
        };

        match (top_connects, bottom_connects, left_connects, right_connects) {
          (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => {
            grid[y][x] = Trace::Vertical;
            updated = true;
          }
          (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => {
            grid[y][x] = Trace::Horizontal;
            updated = true;
          }
          (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => {
            grid[y][x] = Trace::TopRight;
            updated = true;
          }
          (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => {
            grid[y][x] = Trace::TopLeft;
            updated = true;
          }
          (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => {
            grid[y][x] = Trace::BottomRight;
            updated = true;
          }
          (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => {
            grid[y][x] = Trace::BottomLeft;
            updated = true;
          }
          _ => {}
        }
      }
    }
  }

  println!("Final grid:");
  for row in &grid {
    for trace in row {
      let c = match trace {
        Trace::Broken => '#',
        Trace::Damaged => '.',
        Trace::Horizontal => '-',
        Trace::Vertical => '|',
        Trace::BottomLeft => '7',
        Trace::BottomRight => 'F',
        Trace::TopLeft => 'J',
        Trace::TopRight => 'L',
      };
      print!("{}", c);
    }
    println!();
  }

  let mut sum = 0;
  for (y, row) in grid.iter().enumerate() {
    for (x, cell) in row.iter().enumerate() {
      let base = match cell {
        Trace::Broken | Trace::Damaged => 0,
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BottomRight => 5,
        Trace::BottomLeft => 7,
        Trace::TopRight => 11,
        Trace::TopLeft => 13,
      };

      sum += base * (1 + y + (1000 * x));
    }
  }

  println!("Sum: {}", sum);

  let total_cells = grid
    .iter()
    .flatten()
    .filter(|&&cell| cell != Trace::Broken)
    .count();
  complete(&mut grid, total_cells);

  let mut sum2 = 0;
  for (y, row) in grid.iter().enumerate() {
    for (x, cell) in row.iter().enumerate() {
      let base = match cell {
        Trace::Broken | Trace::Damaged => 0,
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BottomRight => 5,
        Trace::BottomLeft => 7,
        Trace::TopRight => 11,
        Trace::TopLeft => 13,
      };

      sum2 += base * (1 + y + (1000 * x));
    }
  }

  println!("Sum 2: {}", sum2);
}
