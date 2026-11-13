//! Module loaded inside FM27 so the app can read and change player data while
//! the game runs. It listens on a private local socket and never touches code.

pub mod hex;
pub mod memory;
pub mod protocol;
pub mod scan;
#[cfg(target_os = "macos")]
mod server;

#[cfg(target_os = "macos")]
mod module {
    use std::env;
    use std::thread;

    const GAME_EXECUTABLE: &str = "Football Manager 27";

    /// Stops the game's helper processes from loading this module too.
    fn forget_injection() {
        // Runs before any other thread of ours exists.
        unsafe { env::remove_var("DYLD_INSERT_LIBRARIES") };
    }

    fn is_game_process() -> bool {
        env::current_exe()
            .ok()
            .and_then(|path| path.file_name().map(|name| name == GAME_EXECUTABLE))
            .unwrap_or(false)
    }

    extern "C" fn start() {
        forget_injection();
        if is_game_process() {
            let _ = thread::Builder::new().name("fm27-live".into()).spawn(crate::server::run);
        }
    }

    #[used]
    #[unsafe(link_section = "__DATA,__mod_init_func")]
    static START: extern "C" fn() = start;
}
