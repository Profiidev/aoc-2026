use std::cmp::Ordering;

#[derive(Debug, Clone, Copy)]
enum Inst {
  Add {
    value: i64,
  },
  Sub {
    value: i64,
  },
  AddCond {
    value: i64,
    compare: i64,
    op: Ordering,
  },
  SubCond {
    value: i64,
    compare: i64,
    op: Ordering,
  },
}

pub fn run(input: String) {
  let mut instructions: Vec<Inst> = Vec::new();
  for line in input.trim().lines() {
    let line = line.trim().strip_prefix("acc = ").unwrap();
    let parts = line.split_whitespace().collect::<Vec<&str>>();

    if line.starts_with("acc") {
      let value: i64 = parts[2].parse().unwrap();

      if parts.len() == 3 {
        instructions.push(Inst::Add { value });
      } else {
        let compare: i64 = parts[6].parse().unwrap();
        let op = match parts[5] {
          "<" => Ordering::Less,
          ">" => Ordering::Greater,
          _ => panic!("Unknown operator"),
        };
        instructions.push(Inst::AddCond { value, compare, op });
      }
    } else {
      let value: i64 = parts[0].parse().unwrap();

      if parts.len() == 3 {
        instructions.push(Inst::Sub { value });
      } else {
        let compare: i64 = parts[6].parse().unwrap();
        let op = match parts[5] {
          "<" => Ordering::Less,
          ">" => Ordering::Greater,
          _ => panic!("Unknown operator"),
        };
        instructions.push(Inst::SubCond { value, compare, op });
      }
    }
  }

  let mut acc: i64 = 2026;
  for inst in &instructions {
    match *inst {
      Inst::Add { value } => {
        acc += value;
      }
      Inst::Sub { value } => {
        acc = value - acc;
      }
      Inst::AddCond { value, compare, op } => {
        if acc.cmp(&compare) == op {
          acc += value;
        }
      }
      Inst::SubCond { value, compare, op } => {
        if acc.cmp(&compare) == op {
          acc = value - acc;
        }
      }
    }
  }

  println!("Final accumulator value: {}", acc);

  instructions.reverse();
  let mut possible_ranges: Vec<(i128, i128)> = vec![(2026, 2026)];

  for inst in &instructions {
    let mut new_ranges: Vec<(i128, i128)> = Vec::with_capacity(possible_ranges.len() * 2);
    for &(lo, hi) in &possible_ranges {
      match *inst {
        Inst::Add { value } => {
          let v = value as i128;
          new_ranges.push((lo - v, hi - v));
        }
        Inst::Sub { value } => {
          let v = value as i128;
          new_ranges.push((v - hi, v - lo));
        }
        Inst::AddCond { value, compare, op } => {
          let v = value as i128;
          let c = compare as i128;
          push_if_valid(&mut new_ranges, intersect_cond(lo - v, hi - v, c, op, true));
          push_if_valid(&mut new_ranges, intersect_cond(lo, hi, c, op, false));
        }
        Inst::SubCond { value, compare, op } => {
          let v = value as i128;
          let c = compare as i128;
          push_if_valid(&mut new_ranges, intersect_cond(v - hi, v - lo, c, op, true));
          push_if_valid(&mut new_ranges, intersect_cond(lo, hi, c, op, false));
        }
      }
    }
    possible_ranges = merge_ranges(new_ranges);
  }

  let total_possible_inputs: i128 = possible_ranges.iter().map(|&(lo, hi)| hi - lo + 1).sum();
  println!("Number of possible inputs: {}", total_possible_inputs);
}

fn push_if_valid(ranges: &mut Vec<(i128, i128)>, (lo, hi): (i128, i128)) {
  if lo <= hi {
    ranges.push((lo, hi));
  }
}

fn intersect_cond(lo: i128, hi: i128, compare: i128, op: Ordering, taken: bool) -> (i128, i128) {
  match (op, taken) {
    (Ordering::Less, true) => (lo, hi.min(compare - 1)),
    (Ordering::Less, false) => (lo.max(compare), hi),
    (Ordering::Greater, true) => (lo.max(compare + 1), hi),
    (Ordering::Greater, false) => (lo, hi.min(compare)),
    (Ordering::Equal, _) => unreachable!(),
  }
}

fn merge_ranges(mut ranges: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
  if ranges.is_empty() {
    return ranges;
  }
  ranges.sort_unstable();
  let mut merged: Vec<(i128, i128)> = Vec::with_capacity(ranges.len());
  let mut current = ranges[0];
  for &(lo, hi) in &ranges[1..] {
    if lo <= current.1 + 1 {
      current.1 = current.1.max(hi);
    } else {
      merged.push(current);
      current = (lo, hi);
    }
  }
  merged.push(current);
  merged
}
