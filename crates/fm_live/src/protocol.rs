use crate::hex;
use crate::memory::Memory;
use crate::scan::{self, MAX_RESULTS, MAX_WRITE_LEN};

/// Raised whenever the commands change, so the app can spot an old module
/// still running inside a game that was opened before an update.
pub const PROTOCOL_VERSION: u32 = 3;

/// Handles one line and returns the reply:
/// `PING`, `FIND <hex> <tolerance>`, `READ <address> <len>`,
/// `ALL <marker hex>` with every address, `NEAR <marker hex> <hex> <tolerance>`,
/// `WRITE <address> <expected hex> <new hex>`, and
/// `APPLY <address>:<expected hex>:<new hex> ...`, all or none with the game stopped.
pub fn handle(memory: &impl Memory, line: &str) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let reply = match parts.as_slice() {
        ["PING"] => Some(format!("OK {} {PROTOCOL_VERSION}", memory.pid())),
        ["FIND", pattern, tolerance] => find(memory, pattern, tolerance),
        ["ALL", marker] => all(memory, marker),
        ["NEAR", marker, pattern, tolerance] => near(memory, marker, pattern, tolerance),
        ["READ", address, len] => read(memory, address, len),
        ["WRITE", address, expected, new] => write(memory, address, expected, new),
        ["APPLY", changes @ ..] => apply(memory, changes),
        _ => None,
    };
    reply.unwrap_or_else(|| "ERR request".into())
}

fn find(memory: &impl Memory, pattern: &str, tolerance: &str) -> Option<String> {
    let mut pattern = hex::decode(pattern)?;
    let tolerance = tolerance.parse().ok()?;
    let found = scan::find(memory, &pattern, tolerance);
    pattern.fill(0);
    let shown: Vec<String> = found.iter().take(MAX_RESULTS).map(|a| format!("{a:x}")).collect();
    Some(format!("FOUND {} {}", found.len(), shown.join(" ")).trim_end().to_string())
}

fn all(memory: &impl Memory, marker: &str) -> Option<String> {
    let marker = hex::decode(marker)?;
    let found = scan::find(memory, &marker, 0);
    let shown: Vec<String> = found.iter().map(|a| format!("{a:x}")).collect();
    Some(format!("ALL {} {}", found.len(), shown.join(" ")).trim_end().to_string())
}

fn near(memory: &impl Memory, marker: &str, pattern: &str, tolerance: &str) -> Option<String> {
    let mut marker = hex::decode(marker)?;
    let mut pattern = hex::decode(pattern)?;
    let tolerance = tolerance.parse().ok()?;
    let found = scan::find_after_marker(memory, &marker, &pattern, tolerance);
    marker.fill(0);
    pattern.fill(0);
    let shown: Vec<String> =
        found.iter().take(MAX_RESULTS).map(|(a, d)| format!("{a:x}:{d}")).collect();
    Some(format!("NEAR {} {}", found.len(), shown.join(" ")).trim_end().to_string())
}

fn parse_address(text: &str) -> Option<u64> {
    u64::from_str_radix(text, 16).ok()
}

fn read(memory: &impl Memory, address: &str, len: &str) -> Option<String> {
    let address = parse_address(address)?;
    let len: usize = len.parse().ok()?;
    if len > MAX_WRITE_LEN {
        return None;
    }
    let mut buffer = vec![0u8; len];
    Some(if memory.read(address, &mut buffer) {
        format!("OK {}", hex::encode(&buffer))
    } else {
        "ERR read".into()
    })
}

fn apply(memory: &impl Memory, changes: &[&str]) -> Option<String> {
    let parse = |change: &&str| {
        let mut parts = change.split(':');
        let address = parse_address(parts.next()?)?;
        let change = (address, hex::decode(parts.next()?)?, hex::decode(parts.next()?)?);
        parts.next().is_none().then_some(change)
    };
    let changes = changes.iter().map(parse).collect::<Option<Vec<scan::Change>>>()?;
    Some(match scan::apply_checked(memory, &changes) {
        Ok(()) => "OK".into(),
        Err(error) => format!("ERR {error:?}"),
    })
}

fn write(memory: &impl Memory, address: &str, expected: &str, new: &str) -> Option<String> {
    let address = parse_address(address)?;
    let expected = hex::decode(expected)?;
    let new = hex::decode(new)?;
    Some(match scan::write_checked(memory, address, &expected, &new) {
        Ok(()) => "OK".into(),
        Err(error) => format!("ERR {error:?}"),
    })
}
