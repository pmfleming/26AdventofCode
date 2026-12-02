use dialoguer::Select;
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, error::Error, io::{self, IsTerminal, Read}};

type Solver = fn(&[u8]) -> Result<u128, Box<dyn Error>>;
const SHED_INPUT: &str = "input.txt";
const FARMLAND_INPUT: &str = "input-day2.txt";
const MOST_COMMON_COUNT: usize = 3;
const LEAST_COMMON_COUNT: usize = 3;
const OPTIONS: &[(&str, &str, Solver)] = &[
    ("Day 1 - Dusty Shed, Most common", SHED_INPUT, |input| common_ids_product(input, true, MOST_COMMON_COUNT)),
    ("Day 1 - Dusty Shed, Least common", SHED_INPUT, |input| common_ids_product(input, false, LEAST_COMMON_COUNT)),
    ("Day 2 - Fulminating Farmland, Current Waypoints", FARMLAND_INPUT, |input| robot_distance(input, false)),
    ("Day 2 - Fulminating Farmland, Longest Waypoints", FARMLAND_INPUT, |input| robot_distance(input, true)),
];

fn common_ids_product(input: &[u8], most: bool, k: usize) -> Result<u128, Box<dyn Error>> {
    if k == 0 { return Err("k must be at least 1".into()); }
    let mut counts: HashMap<u64, usize> = HashMap::new();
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

fn robot_distance(program: &[u8], longest: bool) -> Result<u128, Box<dyn Error>> {
    let waypoints = b"roygbv";
    let lap = waypoints.len();
    let program = program.trim_ascii_end();
    let (mut current, mut distance, mut last_offset) = (0, 0, 0);
    for &instruction in program {
        let next = waypoints.iter().position(|&color| color == instruction)
            .ok_or("invalid waypoint: expected r, o, y, g, b, or v")?;
        if longest {
            last_offset = last_offset.max((lap - next) % lap);
        } else {
            distance += ((next + lap - current - 1) % lap + 1) as u128;
            current = next;
        }
    }
    if longest {
        // The backward gaps between greedy moves add up to the final offset from red.
        distance = lap as u128 * program.len() as u128 - last_offset as u128;
    }
    Ok(distance)
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args_os().len() > 1 {
        return Err("this program takes no command-line arguments".into());
    }
    if !io::stdin().is_terminal() {
        let mut input = Vec::new();
        io::stdin().lock().read_to_end(&mut input)?;
        println!("{}", common_ids_product(&input, true, MOST_COMMON_COUNT)?);
        return Ok(());
    }

    let labels = OPTIONS.iter().map(|(label, ..)| label);
    let menu = Select::new().with_prompt("Use ↑/↓ and Enter").items(labels).default(0);
    if let Some(selected) = menu.interact_opt()? {
        let (_, file, solve) = OPTIONS[selected];
        println!("{}", solve(&std::fs::read(file)?)?);
    }
    Ok(())
}
