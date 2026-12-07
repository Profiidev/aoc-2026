use std::collections::HashMap;

#[derive(Debug)]
enum Instruction {
  Exact { x: i32, y: i32 },
  Relative { dx: i32, dy: i32, to: String },
  Between { a: String, b: String },
}

pub fn run(input: String) {
  let mut instructions = HashMap::new();

  for line in input.trim().lines() {
    let (id, instruction) = line.split_once(" is ").unwrap();
    let id = id.trim().to_string();
    let instruction = instruction.trim();

    let instruction = if instruction.contains("between") {
      let (a, b) = instruction
        .strip_prefix("between ")
        .unwrap()
        .split_once(" and ")
        .unwrap();

      Instruction::Between {
        a: a.trim().to_string(),
        b: b.trim().to_string(),
      }
    } else if instruction.contains("at") {
      let (x, y) = instruction
        .strip_prefix("at ")
        .unwrap()
        .split_once(",")
        .unwrap();
      Instruction::Exact {
        x: x.trim().parse::<i32>().unwrap(),
        y: y.trim().parse::<i32>().unwrap(),
      }
    } else {
      let (xy, to) = instruction.split_once(" from ").unwrap();
      let (dx, dy) = xy.split_once(",").unwrap();
      Instruction::Relative {
        dx: dx.trim().parse::<i32>().unwrap(),
        dy: dy.trim().parse::<i32>().unwrap(),
        to: to.trim().to_string(),
      }
    };

    instructions.insert(id, instruction);
  }

  let mut locations = HashMap::new();
  let shovel = find_location("SHOVEL", &instructions, &mut locations);
  println!("SHOVEL is at: {},{}", shovel.0, shovel.1);
}

fn find_location(
  id: &str,
  instructions: &HashMap<String, Instruction>,
  locations: &mut HashMap<String, (i32, i32)>,
) -> (i32, i32) {
  if let Some(location) = locations.get(id) {
    return *location;
  }

  match instructions.get(id) {
    Some(Instruction::Exact { x, y }) => {
      locations.insert(id.to_string(), (*x, *y));
      (*x, *y)
    }
    Some(Instruction::Relative { dx, dy, to }) => {
      let (to_x, to_y) = find_location(to, instructions, locations);
      let x = to_x + dx;
      let y = to_y + dy;
      locations.insert(id.to_string(), (x, y));
      (x, y)
    }
    Some(Instruction::Between { a, b }) => {
      let (a_x, a_y) = find_location(a, instructions, locations);
      let (b_x, b_y) = find_location(b, instructions, locations);
      let x = (a_x + b_x) / 2;
      let y = (a_y + b_y) / 2;
      locations.insert(id.to_string(), (x, y));
      (x, y)
    }
    None => panic!("No instruction found for id: {}", id),
  }
}
