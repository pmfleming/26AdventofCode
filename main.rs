use dialoguer::Select;
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, error::Error}; // io::{self, IsTerminal, Read}};

type Solver = fn(&[u8]) -> Result<u128, Box<dyn Error>>;
const SHED_INPUT: &str = "input.txt";
const FARMLAND_INPUT: &str = "input-day2.txt";
const SQUARES_INPUT: &str = "input-day3.txt";
const BARCODE_INPUT: &str = "input-day4.txt";
const MICROWAVE_INPUT: &str = "input-day5.txt";
const MOST_COMMON_COUNT: usize = 3;
const LEAST_COMMON_COUNT: usize = 3;
const MICROWAVE_PRESSES: usize = 3;
const OPTIONS: &[(&str, &str, Solver)] = &[
    ("Day 1 - Dusty Shed, Most common", SHED_INPUT, |input| common_ids_product(input, true, MOST_COMMON_COUNT)),
    ("Day 1 - Dusty Shed, Least common", SHED_INPUT, |input| common_ids_product(input, false, LEAST_COMMON_COUNT)),
    ("Day 2 - Fulminating Farmland, Current Waypoints", FARMLAND_INPUT, |input| robot_distance(input, false)),
    ("Day 2 - Fulminating Farmland, Longest Waypoints", FARMLAND_INPUT, |input| robot_distance(input, true)),
    ("Day 3 - Foggy Forest, Squares", SQUARES_INPUT, |input| count_squares(input, false)),
    ("Day 3 - Foggy Forest, Squares (Rotated)", SQUARES_INPUT, |input| count_squares(input, true)),
    ("Day 4 - Perilous Pier, Printer Instructions", BARCODE_INPUT, |input| barcode_instructions(input, false)),
    ("Day 4 - Perilous Pier, Printer Instructions (Giant Barcode)", BARCODE_INPUT, |input| barcode_instructions(input, true)),
    ("Day 5 - Rhythmic Factory, Reachable Sum", MICROWAVE_INPUT, |input| microwave_sum(input, Some(MICROWAVE_PRESSES))),
    ("Day 5 - Rhythmic Factory, Reachable Sum (Unlimited)", MICROWAVE_INPUT, |input| microwave_sum(input, None)),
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

fn count_squares(input: &[u8], rotated: bool) -> Result<u128, Box<dyn Error>> {
    let mut width = None;
    let mut grid = Vec::with_capacity(input.len());
    let (mut trees, mut rows) = (Vec::new(), vec![0]);
    for (y, line) in input.strip_suffix(b"\n").unwrap_or(input).split(|&b| b == b'\n').enumerate() {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if *width.get_or_insert(line.len()) != line.len() {
            return Err("expected a rectangular forest map".into());
        }
        let base = grid.len();
        grid.extend_from_slice(line);
        for (x, &b) in line.iter().enumerate() {
            if b == b'#' { trees.push((x, y, base + x)); }
        }
        rows.push(trees.len());
    }
    let (height, width) = (rows.len() - 1, width.unwrap_or(0));

    let mut squares = 0u64;
    // Use the edge heading right from the topmost corner, breaking ties to the left.
    for (i, &(x, y, a)) in trees[..rows[height.saturating_sub(1)]].iter().enumerate() {
        let max_y = y + if rotated { x.min(height - 2 - y) } else { 0 };
        for &(rx, ry, b) in &trees[i + 1..rows[max_y + 1]] {
            if rx > x && ry + (rx - x) < height {
                let step = (rx - x) * width - (ry - y);
                squares += u64::from((grid[a + step] == b'#') & (grid[b + step] == b'#'));
            }
        }
    }
    Ok(u128::from(squares))
}

fn barcode_instructions(input: &[u8], joined: bool) -> Result<u128, Box<dyn Error>> {
    let shortest = |barcode: &[u8]| {
        (1..barcode.len()).find(|&period| {
            // Readable colors at the same offset in each repeat must agree.
            (0..period.min(barcode.len() - period)).all(|offset| {
                let mut colors = barcode[offset..].iter().step_by(period).filter(|&&color| color != b'?');
                colors.next().is_none_or(|first| colors.all(|color| color == first))
            })
        }).unwrap_or(barcode.len())
    };
    let total = if joined {
        let mut barcode = input.to_vec();
        barcode.retain(|color| !color.is_ascii_whitespace());
        shortest(&barcode)
    } else {
        input.split(u8::is_ascii_whitespace).map(shortest).sum()
    };
    Ok(total as u128)
}

fn microwave_sum(input: &[u8], max_presses: Option<usize>) -> Result<u128, Box<dyn Error>> {
    #[derive(Clone, Copy)]
    enum Button<'a> { Append(u128, u128), Mul(u128), Div(u128), Replace(&'a str, &'a str), Oct, Bksp }

    let parse_digits = |s: &str| -> Result<u128, Box<dyn Error>> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid number in button: {s}").into());
        }
        Ok(s.parse()?)
    };

    let mut buttons = Vec::new();
    for tok in std::str::from_utf8(input)?.split_whitespace() {
        let inner = tok.strip_prefix('[').and_then(|s| s.strip_suffix(']')).ok_or("invalid button")?;
        let button = if inner == "oct" {
            Button::Oct
        } else if inner == "bksp" {
            Button::Bksp
        } else if let Some(a) = inner.strip_prefix('*') {
            Button::Mul(parse_digits(a)?)
        } else if let Some(a) = inner.strip_prefix('/') {
            let n = parse_digits(a)?;
            if n == 0 { return Err("division by zero button".into()); }
            Button::Div(n)
        } else if let Some((a, b)) = inner.split_once("->") {
            parse_digits(a)?;
            parse_digits(b)?;
            Button::Replace(a, b)
        } else {
            let pow10 = 10u128.checked_pow(inner.len() as u32).ok_or("button value too large")?;
            Button::Append(parse_digits(inner)?, pow10)
        };
        buttons.push(button);
    }

    let mut visited = HashSet::from([0u128]);
    let mut frontier = vec![0u128];
    for _ in 0..max_presses.unwrap_or(usize::MAX) {
        if frontier.is_empty() { break; }
        let mut next = Vec::new();
        for &v in &frontier {
            for &button in &buttons {
                let result = (|| Ok::<_, Box<dyn Error>>(match button {
                    Button::Append(a, pow10) => v.checked_mul(pow10).and_then(|x| x.checked_add(a)).ok_or("overflow")?,
                    Button::Mul(a) => v.checked_mul(a).ok_or("overflow")?,
                    Button::Div(a) => v / a,
                    Button::Replace(a, b) => v.to_string().replace(a, b).parse()?,
                    Button::Oct => format!("{v:o}").parse()?,
                    Button::Bksp => v / 10,
                }))();
                // In unlimited mode, any result over four digits leaves v unchanged.
                if max_presses.is_none() && !matches!(result, Ok(0..=9_999)) { continue; }
                let nv = result?;
                if visited.insert(nv) { next.push(nv); }
            }
        }
        frontier = next;
    }
    visited.into_iter().try_fold(0u128, |sum, v| sum.checked_add(v))
        .ok_or_else(|| "sum exceeds u128::MAX".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args_os().len() > 1 {
        return Err("this program takes no command-line arguments".into());
    }
 //   if !io::stdin().is_terminal() {
 //       let mut input = Vec::new();
 //       io::stdin().lock().read_to_end(&mut input)?;
 //       println!("{}", common_ids_product(&input, true, MOST_COMMON_COUNT)?);
 //       return Ok(());
 //   }

    let labels = OPTIONS.iter().map(|(label, ..)| label);
    let menu = Select::new().with_prompt("Use ↑/↓ and Enter").items(labels).default(0);
    if let Some(selected) = menu.interact_opt()? {
        let (_, file, solve) = OPTIONS[selected];
        println!("{}", solve(&std::fs::read(file)?)?);
    }
    Ok(())
}
