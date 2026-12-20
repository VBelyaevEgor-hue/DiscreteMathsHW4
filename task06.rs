use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

type Clause = BTreeSet<i32>;

const DEMO: &str = r#"
c 1 2 0
c -1 3 0
c -2 3 0
c -3 0
r 2 4 3 -1 0
r 3 4 3 -2 0
r 1 5 1 2 0
r 7 6 2 0
"#;

const NO_UNITS: &str = r#"
c 1 2 0
c 1 -2 0
c -1 2 0
c -1 -2 0
r 1 2 2 1 0
r 3 4 2 -1 0
r 5 6 1 0
"#;

const PIGEONS: &str = r#"
c 1 2 0
c 3 4 0
c 5 6 0
c -1 -3 0
c -1 -5 0
c -3 -5 0
c -2 -4 0
c -2 -6 0
c -4 -6 0
r 1 4 1 2 -3 0
r 1 5 1 2 -5 0
r 2 6 3 4 -5 0
r 10 2 3 2 4 0
r 11 3 5 2 6 0
r 12 3 5 4 6 0
r 13 8 2 4 -6 0
r 15 16 6 4 0
r 9 17 4 -6 0
r 14 18 6 2 0
r 7 19 2 -4 0
r 17 20 4 0
"#;

fn parse_clause(words: &[&str]) -> Result<Clause, String> {
    if words.last() != Some(&"0") {
        return Err("нет завершающего нуля".into());
    }
    let mut clause = Clause::new();
    for word in &words[..words.len() - 1] {
        let lit: i32 = word.parse().map_err(|_| format!("неверный литерал {word}"))?;
        if lit == 0 || lit == i32::MIN {
            return Err("недопустимый литерал".into());
        }
        clause.insert(lit);
    }
    Ok(clause)
}

fn is_resolvent(a: &Clause, b: &Clause, pivot: i32, claimed: &Clause) -> bool {
    if pivot <= 0 {
        return false;
    }
    for p in [pivot, -pivot] {
        if a.contains(&p) && b.contains(&-p) {
            let mut result = a.clone();
            result.remove(&p);
            let mut other = b.clone();
            other.remove(&-p);
            result.extend(other);
            if &result == claimed {
                return true;
            }
        }
    }
    false
}

fn verify(input: &str, verbose: bool) -> bool {
    let mut clauses: Vec<Option<Clause>> = Vec::new();
    let mut derived = false;
    let mut valid = true;
    for (line_no, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let id = clauses.len() + 1;
        let parsed: Result<Option<Clause>, String> = match words[0] {
            "c" if !derived => parse_clause(&words[1..]).map(Some),
            "r" if words.len() >= 5 => {
                derived = true;
                let p = words[1].parse::<usize>().ok();
                let q = words[2].parse::<usize>().ok();
                let pivot = words[3].parse::<i32>().ok();
                match (p, q, pivot, parse_clause(&words[4..])) {
                    (Some(p), Some(q), Some(v), Ok(claimed)) => {
                        let parents = p.checked_sub(1).and_then(|i| clauses.get(i))
                            .zip(q.checked_sub(1).and_then(|i| clauses.get(i)));
                        match parents {
                            Some((Some(a), Some(b))) if is_resolvent(a, b, v, &claimed) => {
                                Ok(Some(claimed))
                            }
                            _ => Ok(None),
                        }
                    }
                    (_, _, _, Err(e)) => Err(e),
                    _ => Err("неверные номера родителей или переменной".into()),
                }
            }
            _ => Err("ожидалась строка c или r".into()),
        };
        match parsed {
            Ok(Some(clause)) => {
                if verbose {
                    println!("{id}: OK {clause:?}");
                }
                clauses.push(Some(clause));
            }
            Ok(None) => {
                if verbose {
                    println!("{id}: ОШИБКА резолюции");
                }
                valid = false;
                clauses.push(None);
            }
            Err(error) => {
                if verbose {
                    println!("Строка {}: {error}", line_no + 1);
                }
                return false;
            }
        }
    }
    let empty = matches!(clauses.last(), Some(Some(c)) if c.is_empty());
    if verbose {
        println!("Последний дизъюнкт пуст: {empty}; вердикт: {}", valid && empty);
    }
    valid && empty
}

fn main() {
    let arg = env::args().nth(1);
    if let Some(path) = arg {
        let input = if path == "-" {
            let mut text = String::new();
            io::stdin().read_to_string(&mut text).map(|_| text)
        } else {
            fs::read_to_string(path)
        };
        match input {
            Ok(text) => process::exit(if verify(&text, true) { 0 } else { 1 }),
            Err(error) => {
                eprintln!("Ошибка чтения: {error}");
                process::exit(2);
            }
        }
    }
    for (name, proof, expected) in [
        ("Исходная КНФ", DEMO.to_string(), true),
        ("КНФ без единиц", NO_UNITS.to_string(), true),
        ("Три голубя, две норы", PIGEONS.to_string(), true),
        ("Неверный шаг", DEMO.replace("r 7 6 2 0", "r 7 6 2 1 0"), false),
    ] {
        println!("\n{name}");
        if verify(&proof, true) != expected {
            eprintln!("Неожиданный результат теста");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_proofs() {
        for proof in [DEMO, NO_UNITS, PIGEONS] {
            assert!(verify(proof, false));
        }
    }

    #[test]
    fn rejects_bad_steps_and_missing_empty_clause() {
        assert!(!verify(&DEMO.replace("r 7 6 2 0", "r 7 6 2 1 0"), false));
        assert!(!verify("c 1 0\nr 1 9 1 0", false));
        assert!(!verify("c 1 0", false));
        assert!(!verify("c 1 0\nc -1 0\nr 1 2 0 0", false));
    }
}
