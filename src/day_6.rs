use std::collections::HashMap;

pub fn run(input: String) {
  let mut connections = HashMap::new();

  for line in input.trim().lines() {
    let (id, id_connections) = line.split_once("-").unwrap();
    let id = id.trim().parse::<u32>().unwrap();

    let id_connections = id_connections
      .split(",")
      .map(|s| s.trim().parse::<u32>().unwrap())
      .collect::<Vec<u32>>();

    connections
      .entry(id)
      .or_insert_with(Vec::new)
      .extend(id_connections.clone());
    for id_connection in id_connections {
      connections
        .entry(id_connection)
        .or_insert_with(Vec::new)
        .push(id);
    }
  }

  let degrees = connections
    .iter_mut()
    .map(|(id, v)| {
      (*id, {
        v.sort_unstable();
        v.dedup();
        v.len() as u32
      })
    })
    .collect::<HashMap<u32, u32>>();

  let degree_2 = degrees
    .iter()
    .filter(|&(_, degree)| *degree == 2)
    .map(|(&id, _)| id)
    .collect::<Vec<u32>>();

  let degree_3 = degrees
    .iter()
    .filter(|&(_, degree)| *degree == 3)
    .map(|(&id, _)| id)
    .collect::<Vec<u32>>();

  let edge_length = degree_3.len() / 4 + 2;
  let mut map = vec![vec![0; edge_length]; edge_length];

  map[0][0] = degree_2[0];
  map[0][1] = connections[&degree_2[0]][0];
  for i in 0..edge_length - 3 {
    map[0][i + 2] = connections[&map[0][i + 1]]
      .iter()
      .find(|&&id| id != map[0][i] && degrees[&id] == 3)
      .unwrap()
      .to_owned();
  }

  map[0][edge_length - 1] = connections[&map[0][edge_length - 2]]
    .iter()
    .find(|&&id| id != map[0][edge_length - 3] && degrees[&id] == 2)
    .unwrap()
    .to_owned();
  map[1][edge_length - 1] = connections[&map[0][edge_length - 1]]
    .iter()
    .find(|&&id| id != map[0][edge_length - 2] && degrees[&id] == 3)
    .unwrap()
    .to_owned();
  for i in 0..edge_length - 3 {
    map[i + 2][edge_length - 1] = connections[&map[i + 1][edge_length - 1]]
      .iter()
      .find(|&&id| id != map[i][edge_length - 1] && degrees[&id] == 3)
      .unwrap()
      .to_owned();
  }

  map[edge_length - 1][edge_length - 1] = connections[&map[edge_length - 2][edge_length - 1]]
    .iter()
    .find(|&&id| id != map[edge_length - 3][edge_length - 1] && degrees[&id] == 2)
    .unwrap()
    .to_owned();
  map[edge_length - 1][edge_length - 2] = connections[&map[edge_length - 1][edge_length - 1]]
    .iter()
    .find(|&&id| id != map[edge_length - 2][edge_length - 1] && degrees[&id] == 3)
    .unwrap()
    .to_owned();
  for i in 0..edge_length - 3 {
    map[edge_length - 1][edge_length - 3 - i] = connections
      [&map[edge_length - 1][edge_length - 2 - i]]
      .iter()
      .find(|&&id| id != map[edge_length - 1][edge_length - 1 - i] && degrees[&id] == 3)
      .unwrap()
      .to_owned();
  }

  map[edge_length - 1][0] = connections[&map[edge_length - 1][1]]
    .iter()
    .find(|&&id| id != map[edge_length - 1][2] && degrees[&id] == 2)
    .unwrap()
    .to_owned();
  map[edge_length - 2][0] = connections[&map[edge_length - 1][0]]
    .iter()
    .find(|&&id| id != map[edge_length - 1][1] && degrees[&id] == 3)
    .unwrap()
    .to_owned();
  for i in 0..edge_length - 3 {
    map[edge_length - 3 - i][0] = connections[&map[edge_length - 2 - i][0]]
      .iter()
      .find(|&&id| id != map[edge_length - 1 - i][0] && degrees[&id] == 3)
      .unwrap()
      .to_owned();
  }

  for i in 0..edge_length - 2 {
    for j in 0..edge_length - 2 {
      let up = &connections[&map[i][j + 1]];
      let left = &connections[&map[i + 1][j]];
      let common = up
        .iter()
        .find(|&&id| left.contains(&id) && degrees[&id] == 4 && id != map[i][j])
        .unwrap();
      map[i + 1][j + 1] = *common;
    }
  }

  println!("Center: {}", map[edge_length / 2][edge_length / 2]);

  let n = edge_length;
  let mut pos = HashMap::with_capacity(n * n);
  for (x, col) in map.iter().enumerate() {
    for (y, &id) in col.iter().enumerate() {
      pos.insert(id, (x as isize, y as isize));
    }
  }

  let (c1x, c1y) = pos[&1];
  let (c2x, c2y) = pos[&2];
  let (c3x, c3y) = pos[&3];

  let n_i = n as isize;
  let transform = |x: isize, y: isize, mode: usize| -> (isize, isize) {
    match mode {
      0 => (x, y),
      1 => (n_i - 1 - y, x),
      2 => (n_i - 1 - x, n_i - 1 - y),
      3 => (y, n_i - 1 - x),
      4 => (n_i - 1 - x, y),
      5 => (x, n_i - 1 - y),
      6 => (y, x),
      7 => (n_i - 1 - y, n_i - 1 - x),
      _ => unreachable!(),
    }
  };

  let (mode, dx, dy) = (0..8)
    .find_map(|m| {
      let (t1x, t1y) = transform(c1x, c1y, m);
      let (dx, dy) = (47 - t1x, 30 - t1y);

      let (t2x, t2y) = transform(c2x, c2y, m);
      let (t3x, t3y) = transform(c3x, c3y, m);

      if (t2x + dx, t2y + dy) == (29, 59) && (t3x + dx, t3y + dy) == (56, 35) {
        Some((m, dx, dy))
      } else {
        None
      }
    })
    .expect("No symmetry + translation matched IDs 1, 2, 3");

  let (x_2026_current, y_2026_current) = pos[&2026];
  let (tx, ty) = transform(x_2026_current, y_2026_current, mode);
  println!("2026: ({},{})", tx + dx, ty + dy);
}
