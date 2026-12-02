use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}, error::Error, io::{self, Read}};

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

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let refs: Vec<_> = args.iter().map(String::as_str).collect();
    let (most, k) = match refs.as_slice() {
        [] | ["most"] => (true, 3),
        ["least"] => (false, 3),
        [k] | ["most", k] => (true, k.parse()?),
        ["least", k] => (false, k.parse()?),
        _ => return Err("usage: [most|least] [k]".into()),
    };
    let mut input = Vec::new();
    io::stdin().lock().read_to_end(&mut input)?;
    println!("{}", common_ids_product(&input, most, k)?);
    Ok(())
}
