use std::collections::HashSet;

#[derive(Debug)]
enum Btn {
  Value(u32),
  Multiply(u32),
  Divide(u32),
  Replace { from: u32, to: u32 },
  Oct,
  Bksp,
}

pub fn run(input: String) {
  let mut btns = Vec::new();

  for raw_btn in input.split_whitespace() {
    match &raw_btn[1..raw_btn.len() - 1] {
      "oct" => btns.push(Btn::Oct),
      "bksp" => btns.push(Btn::Bksp),
      mul if mul.starts_with('*') => {
        let value = mul[1..].parse::<u32>().expect("Invalid multiply value");
        btns.push(Btn::Multiply(value));
      }
      div if div.starts_with('/') => {
        let value = div[1..].parse::<u32>().expect("Invalid divide value");
        btns.push(Btn::Divide(value));
      }
      rep if rep.contains("->") => {
        let parts: Vec<&str> = rep.split("->").collect();
        if parts.len() != 2 {
          panic!("Invalid replace format: {}", rep);
        }
        let from = parts[0]
          .parse::<u32>()
          .expect("Invalid replace 'from' value");
        let to = parts[1].parse::<u32>().expect("Invalid replace 'to' value");
        btns.push(Btn::Replace { from, to });
      }
      val => {
        let value = val.parse::<u32>().expect("Invalid value");
        btns.push(Btn::Value(value));
      }
    }
  }

  all_combinations(&btns, false);
  all_combinations(&btns, true);
}

fn all_combinations(btns: &[Btn], max_4_digit: bool) {
  let mut seen = HashSet::new();
  all_combinations_inner(btns, &mut seen, 0, 3, max_4_digit);
  let mut seen = seen.into_iter().map(|(v, _)| v).collect::<Vec<u32>>();
  seen.sort_unstable();
  seen.dedup();
  let sum: u32 = seen.iter().sum();
  println!("Sum of all unique values: {}", sum);
}

fn all_combinations_inner(
  btns: &[Btn],
  seen: &mut HashSet<(u32, isize)>,
  current: u32,
  max_depth: isize,
  max_4_digit: bool,
) {
  if max_depth == 0 && !max_4_digit {
    return;
  }

  for btn in btns {
    let new_value = match btn {
      Btn::Value(v) => current * 10 + v,
      Btn::Multiply(v) => current * v,
      Btn::Divide(v) => current / v,
      Btn::Replace { from, to } => current
        .to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse::<u32>()
        .expect("Failed to parse replaced value"),
      Btn::Oct => format!("{:o}", current)
        .parse::<u32>()
        .expect("Failed to parse octal value"),
      Btn::Bksp => current / 10,
    };

    if new_value.to_string().len() > 4 && max_4_digit {
      continue;
    }

    if seen.insert((new_value, if max_4_digit { 0 } else { max_depth })) {
      all_combinations_inner(btns, seen, new_value, max_depth - 1, max_4_digit);
    }
  }
}
