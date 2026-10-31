use std::env;
use std::fs::{self, Permissions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use crate::memory::ProcessMemory;
use crate::protocol;

const SOCKET_ENV: &str = "FM27_LIVE_SOCKET";
const SOCKET_NAME: &str = "fm27-live.sock";
const OWNER_ONLY: u32 = 0o600;

fn socket_path() -> PathBuf {
    env::var_os(SOCKET_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| env::temp_dir().join(SOCKET_NAME))
}

fn serve(stream: UnixStream, memory: &ProcessMemory) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    for line in BufReader::new(stream).lines() {
        let reply = protocol::handle(memory, &line?);
        writeln!(writer, "{reply}")?;
    }
    Ok(())
}

pub fn run() {
    let path = socket_path();
    let _ = fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return;
    };
    let _ = fs::set_permissions(&path, Permissions::from_mode(OWNER_ONLY));
    let memory = ProcessMemory::current();
    for stream in listener.incoming().flatten() {
        let _ = serve(stream, &memory);
    }
}
