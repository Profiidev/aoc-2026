use std::cmp::Ordering;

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
  for inst in instructions {
    match inst {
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
}
