use std::fs::File;
use std::io::{BufWriter, Write};

type Lit = i32;

#[derive(Clone)]
struct Cnf {
    vars: usize,
    clauses: Vec<Vec<Lit>>,
}

impl Cnf {
    fn new(vars: usize) -> Self {
        Self {
            vars,
            clauses: Vec::new(),
        }
    }

    fn add_clause(&mut self, clause: Vec<Lit>) {
        self.clauses.push(clause);
    }
}

#[derive(Clone, Copy)]
struct Clue {
    r: usize,
    c: usize,
    k: i32,
}

const N: usize = 4;

fn cell_var(r: usize, c: usize) -> Lit {
    (((r - 1) * N + c) as Lit)
}

fn neighbors(r: usize, c: usize) -> Vec<Lit> {
    let mut res = Vec::new();
    for dr in -1i32..=1 {
        for dc in -1i32..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let rr = r as i32 + dr;
            let cc = c as i32 + dc;
            if rr >= 1 && rr <= N as i32 && cc >= 1 && cc <= N as i32 {
                res.push(cell_var(rr as usize, cc as usize));
            }
        }
    }
    res
}

fn add_exactly_k(cnf: &mut Cnf, lits: &[Lit], k: i32) {
    let n = lits.len();
    if n == 0 {
        if k != 0 {
            cnf.add_clause(vec![]);
        }
        return;
    }

    for mask in 0..(1usize << n) {
        let ones = mask.count_ones() as i32;
        if ones == k {
            continue;
        }

        let mut clause = Vec::with_capacity(n);
        for i in 0..n {
            if (mask >> i) & 1 == 1 {
                clause.push(-lits[i]);
            } else {
                clause.push(lits[i]);
            }
        }
        cnf.add_clause(clause);
    }
}

const OPEN_CELLS: &[(usize, usize)] = &[
    (2, 2), (2, 3), (2, 4),
    (3, 2), (3, 3), (3, 4),
    (4, 2), (4, 3), (4, 4),
];

fn make_clues(modified: bool) -> Vec<Clue> {
    vec![
        Clue { r: 2, c: 2, k: 3 },
        Clue { r: 2, c: 3, k: 1 },
        Clue { r: 2, c: 4, k: 1 },

        Clue { r: 3, c: 2, k: if modified { 0 } else { 1 } },
        Clue { r: 3, c: 3, k: 0 },
        Clue { r: 3, c: 4, k: 0 },

        Clue { r: 4, c: 2, k: 1 },
        Clue { r: 4, c: 3, k: 0 },
        Clue { r: 4, c: 4, k: 0 },
    ]
}

fn build_cnf(clues: &[Clue]) -> Cnf {
    let mut cnf = Cnf::new(N * N);

    for &(r, c) in OPEN_CELLS {
        cnf.add_clause(vec![-cell_var(r, c)]);
    }

    for clue in clues {
        let lits = neighbors(clue.r, clue.c);
        add_exactly_k(&mut cnf, &lits, clue.k);
    }

    cnf
}

fn lit_value(lit: Lit, assign: &[Option<bool>]) -> Option<bool> {
    let v = lit.abs() as usize - 1;
    let val = assign[v]?;
    Some(if lit > 0 { val } else { !val })
}

fn propagate(cnf: &Cnf, assign: &mut [Option<bool>]) -> bool {
    loop {
        let mut changed = false;

        for clause in &cnf.clauses {
            let mut sat = false;
            let mut unassigned = Vec::new();

            for &lit in clause {
                match lit_value(lit, assign) {
                    Some(true) => {
                        sat = true;
                        break;
                    }
                    Some(false) => {}
                    None => unassigned.push(lit),
                }
            }

            if sat {
                continue;
            }

            if unassigned.is_empty() {
                return false;
            }

            if unassigned.len() == 1 {
                let lit = unassigned[0];
                let v = lit.abs() as usize - 1;
                let val = lit > 0;

                match assign[v] {
                    Some(old) if old != val => return false,
                    Some(_) => {}
                    None => {
                        assign[v] = Some(val);
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    true
}

fn dpll(cnf: &Cnf, assign: &[Option<bool>]) -> Option<Vec<Option<bool>>> {
    let mut assign = assign.to_vec();

    if !propagate(cnf, &mut assign) {
        return None;
    }

    let mut all_sat = true;
    let mut pick_var: Option<usize> = None;

    for clause in &cnf.clauses {
        let mut sat = false;
        let mut first_unassigned: Option<usize> = None;

        for &lit in clause {
            match lit_value(lit, &assign) {
                Some(true) => {
                    sat = true;
                    break;
                }
                Some(false) => {}
                None => {
                    if first_unassigned.is_none() {
                        first_unassigned = Some(lit.abs() as usize);
                    }
                }
            }
        }

        if !sat {
            all_sat = false;
            match first_unassigned {
                Some(v) => {
                    pick_var = Some(v);
                    break;
                }
                None => return None,
            }
        }
    }

    if all_sat {
        return Some(assign);
    }

    let v = pick_var? - 1;

    for &val in &[false, true] {
        let mut next = assign.clone();
        if next[v].is_none() {
            next[v] = Some(val);
            if let Some(res) = dpll(cnf, &next) {
                return Some(res);
            }
        }
    }

    None
}

fn solve(cnf: &Cnf) -> Option<Vec<bool>> {
    let assign = vec![None; cnf.vars];
    dpll(cnf, &assign).map(|a| {
        a.into_iter()
            .map(|x| x.unwrap_or(false))
            .collect::<Vec<bool>>()
    })
}

fn write_dimacs(path: &str, cnf: &Cnf) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    writeln!(w, "p cnf {} {}", cnf.vars, cnf.clauses.len())?;
    for clause in &cnf.clauses {
        for &lit in clause {
            write!(w, "{} ", lit)?;
        }
        writeln!(w, "0")?;
    }

    Ok(())
}

fn print_grid(model: &[bool]) {
    for r in 1..=N {
        for c in 1..=N {
            let v = cell_var(r, c) as usize - 1;
            print!("{} ", if model[v] { "M" } else { "." });
        }
        println!();
    }
}

fn collect_mines(model: &[bool]) -> Vec<(usize, usize)> {
    let mut res = Vec::new();
    for r in 1..=N {
        for c in 1..=N {
            let v = cell_var(r, c) as usize - 1;
            if model[v] {
                res.push((r, c));
            }
        }
    }
    res
}

fn subset_from_mask(clues: &[Clue], mask: usize) -> Vec<Clue> {
    let mut res = Vec::new();
    for (i, &clue) in clues.iter().enumerate() {
        if mask & (1usize << i) != 0 {
            res.push(clue);
        }
    }
    res
}

fn main() {
    let clues_orig = make_clues(false);
    let cnf_orig = build_cnf(&clues_orig);

    write_dimacs("task5.cnf", &cnf_orig).expect("не удалось записать DIMACS");
    println!("DIMACS записан в task5.cnf");

    let model = solve(&cnf_orig).expect("исходная КНФ должна быть выполнима");
    println!("\nНайденное решение:");
    print_grid(&model);

    let mines = collect_mines(&model);
    println!("Мины: {:?}", mines);

    let mut cnf_block = cnf_orig.clone();
    let mut blocking_clause = Vec::new();

    for v in 1..=(N * N) as Lit {
        if model[(v - 1) as usize] {
            blocking_clause.push(-v);
        } else {
            blocking_clause.push(v);
        }
    }

    cnf_block.add_clause(blocking_clause);

    match solve(&cnf_block) {
        None => println!("\nВторого решения нет: расстановка единственна."),
        Some(other) => {
            println!("\nНайдено ещё одно решение:");
            print_grid(&other);
        }
    }

    let clues_mod = make_clues(true);
    let cnf_mod = build_cnf(&clues_mod);

    println!(
        "\nПосле замены (3,2)=1 на (3,2)=0 КНФ выполнима? {}",
        solve(&cnf_mod).is_some()
    );

    let n = clues_mod.len();
    let mut muses: Vec<Vec<Clue>> = Vec::new();

    for mask in 0..(1usize << n) {
        let subset = subset_from_mask(&clues_mod, mask);
        let cnf_sub = build_cnf(&subset);

        if solve(&cnf_sub).is_some() {
            continue;
        }

        let mut minimal = true;

        for i in 0..n {
            if mask & (1usize << i) != 0 {
                let smaller_mask = mask & !(1usize << i);
                let smaller = subset_from_mask(&clues_mod, smaller_mask);
                let cnf_smaller = build_cnf(&smaller);

                if solve(&cnf_smaller).is_none() {
                    minimal = false;
                    break;
                }
            }
        }

        if minimal {
            muses.push(subset);
        }
    }

    println!("\nМинимальные невыполнимые подмножества подсказок: {}", muses.len());

    for (idx, mus) in muses.iter().enumerate() {
        let labels: Vec<String> = mus
            .iter()
            .map(|c| format!("({},{})={}", c.r, c.c, c.k))
            .collect();

        println!("MUS {}: {}", idx + 1, labels.join(", "));
    }
}