use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
enum Wire {
    Const(bool),
    Lit(i32),
}

impl Wire {
    fn not(self) -> Self {
        match self {
            Self::Const(v) => Self::Const(!v),
            Self::Lit(v) => Self::Lit(-v),
        }
    }
}

#[derive(Default)]
struct Cnf {
    vars: usize,
    clauses: Vec<Vec<i32>>,
}

impl Cnf {
    fn fresh(&mut self) -> Wire {
        self.vars += 1;
        Wire::Lit(self.vars as i32)
    }

    fn add(&mut self, wires: &[Wire]) {
        let mut clause = BTreeSet::new();
        for &wire in wires {
            match wire {
                Wire::Const(true) => return,
                Wire::Const(false) => (),
                Wire::Lit(lit) => {
                    if clause.contains(&-lit) {
                        return;
                    }
                    clause.insert(lit);
                }
            }
        }
        self.clauses.push(clause.into_iter().collect());
    }

    fn xor(&mut self, a: Wire, b: Wire) -> Wire {
        let z = self.fresh();
        self.add(&[a, b, z.not()]);
        self.add(&[a.not(), b.not(), z.not()]);
        self.add(&[a, b.not(), z]);
        self.add(&[a.not(), b, z]);
        z
    }

    fn any(&mut self, inputs: &[Wire]) -> Wire {
        let z = self.fresh();
        for &input in inputs {
            self.add(&[input.not(), z]);
        }
        let mut last = inputs.to_vec();
        last.push(z.not());
        self.add(&last);
        z
    }

    fn solve(&self) -> Option<Vec<i8>> {
        fn search(cnf: &Cnf, mut values: Vec<i8>) -> Option<Vec<i8>> {
            loop {
                let mut changed = false;
                for clause in &cnf.clauses {
                    let mut satisfied = false;
                    let mut unassigned = 0;
                    let mut last = 0;
                    for &lit in clause {
                        let value = values[lit.unsigned_abs() as usize];
                        if value == 0 {
                            unassigned += 1;
                            last = lit;
                        } else if (value == 1) == (lit > 0) {
                            satisfied = true;
                            break;
                        }
                    }
                    if satisfied {
                        continue;
                    }
                    if unassigned == 0 {
                        return None;
                    }
                    if unassigned == 1 {
                        values[last.unsigned_abs() as usize] = if last > 0 { 1 } else { -1 };
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
            let Some(v) = (1..=cnf.vars).find(|&v| values[v] == 0) else {
                return Some(values);
            };
            for value in [-1, 1] {
                let mut branch = values.clone();
                branch[v] = value;
                if let Some(model) = search(cnf, branch) {
                    return Some(model);
                }
            }
            None
        }
        search(self, vec![0; self.vars + 1])
    }
}

fn miter(n: usize, corrected: bool) -> (Cnf, Vec<Wire>) {
    assert!((1..=16).contains(&n));
    let mut cnf = Cnf::default();
    let x: Vec<_> = (0..n).map(|_| cnf.fresh()).collect();
    let zero = Wire::Const(false);
    let shifted_left: Vec<_> = (0..n).map(|i| if i == 0 { zero } else { x[i - 1] }).collect();
    let shifted: Vec<_> = (0..n)
        .map(|i| if i + 1 < n { shifted_left[i + 1] } else { zero }).collect();
    // Маска (1 << (n - 1)) - 1 сохраняет младшие n-1 битов.
    let masked: Vec<_> = (0..n).map(|i| if i + 1 < n { x[i] } else { zero }).collect();
    let (left, right) = if corrected { (&shifted, &masked) } else { (&shifted, &x) };
    let differences: Vec<_> = (0..n).map(|i| cnf.xor(left[i], right[i])).collect();
    let mismatch = cnf.any(&differences);
    cnf.add(&[mismatch]);
    (cnf, x)
}

fn input_value(x: &[Wire], model: &[i8]) -> u32 {
    x.iter().enumerate().fold(0, |acc, (i, wire)| match *wire {
        Wire::Lit(v) if model[v as usize] == 1 => acc | (1 << i),
        _ => acc,
    })
}

fn main() {
    let (first, x) = miter(4, false);
    let model = first.solve().expect("ожидался контрпример");
    let value = input_value(&x, &model);
    let shifted = (value << 1 & 0b1111) >> 1;
    println!("Первый митер: {} переменных, {} дизъюнктов", first.vars, first.clauses.len());
    println!("SAT: x = {value:04b}, (x << 1) >> 1 = {shifted:04b}");
    assert_ne!(value, shifted);

    let (second, _) = miter(4, true);
    let result = second.solve();
    println!("Исправленная схема: {}", if result.is_none() { "UNSAT" } else { "SAT" });
    assert!(result.is_none());

    let (large, _) = miter(16, false);
    println!("n = 16: {} переменных, {} дизъюнктов, {} строк таблицы",
        large.vars, large.clauses.len(), 1u32 << 16);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miter_matches_all_four_bit_inputs() {
        for value in 0..16u32 {
            for corrected in [false, true] {
                let (mut cnf, x) = miter(4, corrected);
                for (i, &bit) in x.iter().enumerate() {
                    cnf.add(&[if value & (1 << i) != 0 { bit } else { bit.not() }]);
                }
                let expected = !corrected && value & 8 != 0;
                assert_eq!(cnf.solve().is_some(), expected);
            }
        }
    }

    #[test]
    fn counts_and_boundary() {
        let (first, _) = miter(4, false);
        assert_eq!((first.vars, first.clauses.len()), (9, 14));
        let (large, _) = miter(16, false);
        assert_eq!((large.vars, large.clauses.len()), (33, 50));
        assert!(miter(1, false).0.solve().is_some());
        assert!(miter(1, true).0.solve().is_none());
    }
}
