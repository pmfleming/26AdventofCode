use dialoguer::Select;
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, error::Error}; // io::{self, IsTerminal, Read}};

type Solver = fn(&[u8]) -> Result<String, Box<dyn Error>>;
const SHED_INPUT: &str = "input.txt";
const FARMLAND_INPUT: &str = "input-day2.txt";
const SQUARES_INPUT: &str = "input-day3.txt";
const BARCODE_INPUT: &str = "input-day4.txt";
const MICROWAVE_INPUT: &str = "input-day5.txt";
const AIRFIELD_INPUT: &str = "input-day6.txt";
const MOST_COMMON_COUNT: usize = 3;
const LEAST_COMMON_COUNT: usize = 3;
const MICROWAVE_PRESSES: usize = 3;
const AIRFIELD_ANCHORS: [(i64, i64); 3] = [(47, 30), (29, 59), (56, 35)];
const AIRFIELD_TARGET: usize = 2026;
const OPTIONS: &[(&str, &str, Solver)] = &[
    ("Day 1 - Dusty Shed, Most common", SHED_INPUT, |input| Ok(common_ids_product(input, true, MOST_COMMON_COUNT)?.to_string())),
    ("Day 1 - Dusty Shed, Least common", SHED_INPUT, |input| Ok(common_ids_product(input, false, LEAST_COMMON_COUNT)?.to_string())),
    ("Day 2 - Fulminating Farmland, Current Waypoints", FARMLAND_INPUT, |input| Ok(robot_distance(input, false)?.to_string())),
    ("Day 2 - Fulminating Farmland, Longest Waypoints", FARMLAND_INPUT, |input| Ok(robot_distance(input, true)?.to_string())),
    ("Day 3 - Foggy Forest, Squares", SQUARES_INPUT, |input| Ok(count_squares(input, false)?.to_string())),
    ("Day 3 - Foggy Forest, Squares (Rotated)", SQUARES_INPUT, |input| Ok(count_squares(input, true)?.to_string())),
    ("Day 4 - Perilous Pier, Printer Instructions", BARCODE_INPUT, |input| Ok(barcode_instructions(input, false)?.to_string())),
    ("Day 4 - Perilous Pier, Printer Instructions (Giant Barcode)", BARCODE_INPUT, |input| Ok(barcode_instructions(input, true)?.to_string())),
    ("Day 5 - Rhythmic Factory, Reachable Sum", MICROWAVE_INPUT, |input| Ok(microwave_sum(input, Some(MICROWAVE_PRESSES))?.to_string())),
    ("Day 5 - Rhythmic Factory, Reachable Sum (Unlimited)", MICROWAVE_INPUT, |input| Ok(microwave_sum(input, None)?.to_string())),
    ("Day 6 - Obscured Airfield, Center Light", AIRFIELD_INPUT, |input| airfield(input, None)),
    ("Day 6 - Obscured Airfield, Light Coordinates", AIRFIELD_INPUT, |input| airfield(input, Some((AIRFIELD_ANCHORS, AIRFIELD_TARGET)))),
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

fn airfield(input: &[u8], target: Option<([(i64, i64); 3], usize)>) -> Result<String, Box<dyn Error>> {
    let mut adj = Vec::<([usize; 4], usize)>::new();
    for line in std::str::from_utf8(input)?.split_ascii_whitespace() {
        let (a, rest) = line.split_once('-').filter(|(_, r)| !r.is_empty()).ok_or("invalid light connections")?;
        let u: usize = a.parse()?;
        for b in rest.split_terminator(',') {
            let v: usize = b.parse()?;
            if adj.len() <= u.max(v) { adj.resize(u.max(v) + 1, ([0; 4], 0)); }
            for (x, y) in [(u, v), (v, u)] {
                let (ns, d) = &mut adj[x];
                if !ns[..*d].contains(&y) {
                    if *d == 4 { return Err("light has more than 4 wires".into()); }
                    ns[*d] = y; *d += 1;
                }
            }
        }
    }

    let bfs = |start: usize| {
        let (mut dist, mut q, mut i) = (vec![-1i64; adj.len()], Vec::with_capacity(adj.len()), 0);
        dist[start] = 0;
        q.push(start);
        while let Some(&u) = q.get(i) {
            i += 1;
            for &v in &adj[u].0[..adj[u].1] {
                if dist[v] < 0 { dist[v] = dist[u] + 1; q.push(v); }
            }
        }
        dist
    };

    let mut corners = adj.iter().enumerate().filter_map(|(light, &(_, degree))| (degree == 2).then_some(light));
    let first = corners.next().ok_or("expected an airfield corner")?;
    let d1 = bfs(first);
    let second = corners.filter(|&light| d1[light] > 0)
        .min_by_key(|&light| d1[light]).ok_or("expected an adjacent airfield corner")?;
    let (d2, span) = (bfs(second), d1[second]);
    let Some((anchors, goal)) = target else {
        let c = (0..adj.len()).find(|&u| d1[u] == span && d2[u] == span)
            .ok_or("expected a single center light")?;
        return Ok(c.to_string());
    };

    let locate = |u: usize| -> Result<(i64, i64), Box<dyn Error>> {
        let &a = d1.get(u).filter(|&&d| d >= 0).ok_or("light missing from airfield")?;
        // Distances from (0, 0) and (span, 0) are x + y and span - x + y.
        let x = (span + a - d2[u]) / 2;
        Ok((x, a - x))
    };
    let ((bx, by), p2, p3, pt) = (locate(1)?, locate(2)?, locate(3)?, locate(goal)?);
    let apply = |(x, y), (a, b, c, d)| (anchors[0].0 + a * (x - bx) + b * (y - by), anchors[0].1 + c * (x - bx) + d * (y - by));
    [(1, 0, 0, 1), (1, 0, 0, -1), (-1, 0, 0, 1), (-1, 0, 0, -1), (0, 1, 1, 0), (0, 1, -1, 0), (0, -1, 1, 0), (0, -1, -1, 0)]
        .into_iter()
        .find(|&m| apply(p2, m) == anchors[1] && apply(p3, m) == anchors[2])
        .map(|m| { let (x, y) = apply(pt, m); format!("{x},{y}") })
        .ok_or_else(|| "no airfield orientation matches the anchor lights".into())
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
