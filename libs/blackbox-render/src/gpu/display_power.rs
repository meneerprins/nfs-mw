//! Whether the display is switched off, as the system does after a while without input.
//!
//! The presentation engine can then hand out window images very slowly, half a second and more apiece. wgpu 30 waits
//! one second for one and takes a longer wait for a lost device, which ends the game (gfx-rs/wgpu#9029, fixed in
//! #11000, which no release has yet). So the renderer asks for none until the display is back and draws its frames
//! into a spare image (`spare_output.rs`).

#[cfg(windows)]
#[path = "display_power/windows.rs"]
mod system;

#[cfg(not(windows))]
mod system {
    pub(crate) fn asleep() -> bool {
        false
    }
}

pub(super) use system::asleep;
