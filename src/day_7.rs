use std::collections::HashMap;

use z3::{
  Solver,
  ast::{Ast, Real},
};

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

    instructions
      .entry(id)
      .or_insert_with(Vec::new)
      .push(instruction);
  }

  let mut x_reals = HashMap::new();
  let mut y_reals = HashMap::new();
  let x_solver = Solver::new();
  let y_solver = Solver::new();
  let two = Real::from_rational(2, 1);

  for (id, instructions) in &instructions {
    let x_real = x_reals
      .entry(id.clone())
      .or_insert_with(|| Real::fresh_const(id))
      .clone();
    let y_real = y_reals
      .entry(id.clone())
      .or_insert_with(|| Real::fresh_const(id))
      .clone();

    for instruction in instructions {
      match instruction {
        Instruction::Exact { x, y } => {
          x_solver.assert(<Real as Ast>::eq(
            &x_real,
            Real::from_rational(*x as i64, 1),
          ));
          y_solver.assert(<Real as Ast>::eq(
            &y_real,
            Real::from_rational(*y as i64, 1),
          ));
        }
        Instruction::Relative { dx, dy, to } => {
          let to_x_real = x_reals
            .entry(to.clone())
            .or_insert_with(|| Real::fresh_const(to))
            .clone();
          let to_y_real = y_reals
            .entry(to.clone())
            .or_insert_with(|| Real::fresh_const(to))
            .clone();

          x_solver.assert(<Real as Ast>::eq(
            &x_real,
            to_x_real + Real::from_rational(*dx as i64, 1),
          ));
          y_solver.assert(<Real as Ast>::eq(
            &y_real,
            to_y_real + Real::from_rational(*dy as i64, 1),
          ));
        }
        Instruction::Between { a, b } => {
          let a_x_real = x_reals
            .entry(a.clone())
            .or_insert_with(|| Real::fresh_const(a))
            .clone();
          let a_y_real = y_reals
            .entry(a.clone())
            .or_insert_with(|| Real::fresh_const(a))
            .clone();
          let b_x_real = x_reals
            .entry(b.clone())
            .or_insert_with(|| Real::fresh_const(b))
            .clone();
          let b_y_real = y_reals
            .entry(b.clone())
            .or_insert_with(|| Real::fresh_const(b))
            .clone();

          x_solver.assert(<Real as Ast>::eq(&(&x_real * &two), a_x_real + b_x_real));
          y_solver.assert(<Real as Ast>::eq(&(&y_real * &two), a_y_real + b_y_real));
        }
      }
    }
  }

  if x_solver.check() == z3::SatResult::Sat && y_solver.check() == z3::SatResult::Sat {
    let x_model = x_solver.get_model().unwrap();
    let y_model = y_solver.get_model().unwrap();

    let (x_num, x_den) = x_model
      .eval(&x_reals["SHOVEL"], true)
      .unwrap()
      .as_rational()
      .unwrap();
    let (y_num, y_den) = y_model
      .eval(&y_reals["SHOVEL"], true)
      .unwrap()
      .as_rational()
      .unwrap();
    println!("SHOVEL is at: {},{}", x_num / x_den, y_num / y_den);

    if let (Some(x_var), Some(y_var)) = (x_reals.get("X"), y_reals.get("X")) {
      let (x_num, x_den) = x_model.eval(x_var, true).unwrap().as_rational().unwrap();
      let (y_num, y_den) = y_model.eval(y_var, true).unwrap().as_rational().unwrap();
      println!("X is at: {},{}", x_num / x_den, y_num / y_den);
    }
  } else {
    panic!("No solution found.");
  }
}
