use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, error::Error, io::{self, IsTerminal, Read}};

// Day 1: (Un)Common IDs Product
fn common_ids_product(input: &[u8], most: bool, k: usize) -> Result<u128, Box<dyn Error>> {
    if k == 0 { return Err("k must be at least 1".into()); }
    let mut counts: HashMap<u64, usize> = HashMap::new();
    // Split raw bytes on ASCII whitespace, parse each token into a u64 with digit/overflow
    // checks (skipping UTF-8 validation), and tally occurrences in the frequency map.
    for tok in input.split(u8::is_ascii_whitespace).filter(|s| !s.is_empty()) {
        let id = tok.iter().try_fold(0u64, |acc, &b| {
            let d = b.wrapping_sub(b'0');
            if d < 10 { acc.checked_mul(10)?.checked_add(u64::from(d)) } else { None }
        }).ok_or("invalid ID")?;
        *counts.entry(id).or_default() += 1;
    }
    let mut heap = BinaryHeap::with_capacity(k);
    // Keep a size-k min-heap of the best (priority, Reverse(id)) entries: `!n` flips order
    // for least-common, ties favor smaller IDs, and weaker entries are rejected at the root.
    for (id, n) in counts {
        let key = (if most { n } else { !n }, Reverse(id));
        if heap.len() < k {
            heap.push(Reverse(key));
        } else if key > heap.peek().unwrap().0 {
            *heap.peek_mut().unwrap() = Reverse(key);
        }
    }
    if heap.len() < k {
        return Err(format!("expected {k} distinct IDs, found {}", heap.len()).into());
    }
    if heap.iter().any(|&Reverse((_, Reverse(id)))| id == 0) { return Ok(0); }
    heap.into_iter()
        .try_fold(1u128, |p, Reverse((_, Reverse(id)))| p.checked_mul(u128::from(id)))
        .ok_or_else(|| "product exceeds u128::MAX".into())
}

// Day 2: Fulminating Farmland
fn robot_distance(program: &[u8]) -> Result<u128, Box<dyn Error>> {
    let waypoints = b"rvbgyo";
    let program = program.trim_ascii_end();
    let mut last_offset = 0;
    for &instruction in program {
        let offset = waypoints.iter().position(|&color| color == instruction)
            .ok_or("invalid waypoint: expected r, o, y, g, b, or v")?;
        last_offset = last_offset.max(offset);
    }
    // Greedy visits colors in backward order, using every repeat before moving on.
    // Each change saves its backward gap from a full lap, totaling the final offset.
    Ok(waypoints.len() as u128 * program.len() as u128 - last_offset as u128)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let refs: Vec<_> = args.iter().map(String::as_str).collect();
    let terminal = io::stdin().is_terminal();
    let mut choice = String::new();
    let (day, options, use_file) = match refs.as_slice() {
        [] if terminal => {
            eprint!("Choose 1 (ID product) or 2 (robot distance): ");
            io::stdin().read_line(&mut choice)?;
            (choice.trim(), &[][..], true)
        }
        ["--day", day, options @ ..] => (*day, options, terminal),
        options => ("1", options, false),
    };
    let id_options = match (day, options) {
        ("1", [] | ["most"]) => Some((true, 3)),
        ("1", ["least"]) => Some((false, 3)),
        ("1", [k] | ["most", k]) => Some((true, k.parse()?)),
        ("1", ["least", k]) => Some((false, k.parse()?)),
        ("2", []) => None,
        _ => return Err("usage: [--day 1] [most|least] [k] or --day 2".into()),
    };
    let mut input = Vec::new();
    if use_file {
        let file = if day == "1" { "input.txt" } else { "input-day2.txt" };
        input = std::fs::read(file)?;
    } else {
        io::stdin().lock().read_to_end(&mut input)?;
    }
    let result = match id_options {
        Some((most, k)) => common_ids_product(&input, most, k)?,
        None => robot_distance(&input)?,
    };
    println!("{result}");
    Ok(())
}
