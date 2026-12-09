#[derive(Debug, PartialEq, Eq)]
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
}
