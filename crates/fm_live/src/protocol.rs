use crate::hex;
use crate::memory::Memory;
use crate::scan::{self, MAX_RESULTS, MAX_WRITE_LEN};

/// Handles one line and returns the reply:
/// `PING`, `FIND <hex> <tolerance>`, `READ <address> <len>`,
/// `WRITE <address> <expected hex> <new hex>`.
pub fn handle(memory: &impl Memory, line: &str) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let reply = match parts.as_slice() {
        ["PING"] => Some(format!("OK {}", std::process::id())),
        ["FIND", pattern, tolerance] => find(memory, pattern, tolerance),
        ["READ", address, len] => read(memory, address, len),
        ["WRITE", address, expected, new] => write(memory, address, expected, new),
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

fn write(memory: &impl Memory, address: &str, expected: &str, new: &str) -> Option<String> {
    let address = parse_address(address)?;
    let expected = hex::decode(expected)?;
    let new = hex::decode(new)?;
    Some(match scan::write_checked(memory, address, &expected, &new) {
        Ok(()) => "OK".into(),
        Err(error) => format!("ERR {error:?}"),
    })
}
