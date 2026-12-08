//! NVIDIA's shader heap for larp.exe. The driver keeps the compiled code of every pipeline in it, 512 MiB unless a
//! driver profile says more, and the game's tens of thousands of pipelines fill that: after some minutes of play the
//! card is lost (0x887A0005). larp.exe reads the heap (`nv-profile`), sets it in a driver profile of its own for
//! larp.exe (`nv-profile --mb`), or deletes that profile (`nv-profile --remove`). A change needs an administrator, so
//! Windows asks the player first. The launcher itself never runs as one.

use windows_sys::Win32::Foundation::ERROR_CANCELLED;

use crate::i18n::{t, tf};
use crate::pc::{Pc, gb};
use crate::settings::Dirs;
use crate::win;
use crate::work::{clean, output};

/// The driver's own size, in MiB.
const DRIVER_MB: u32 = 512;
/// From this size up the heap is enough (larp's guide).
pub const ENOUGH_MB: u32 = 1024;
/// The name of larp's own driver profile.
const PROFILE: &str = "\"Larp (shader heap)\"";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heap {
    pub mb: u32,
    /// Set by larp's own profile, which Undo deletes.
    pub ours: bool,
}

pub fn has(pc: &Pc) -> bool {
    pc.card.contains("NVIDIA")
}

/// The size larp's guide gives: 2048 MiB, or 1024 on cards with 10 GB or less.
pub fn advised(pc: &Pc) -> u32 {
    if gb(pc.card_bytes) > 10.5 { 2048 } else { ENOUGH_MB }
}

/// The heap for larp.exe as larp.exe reads it from the driver. None without an engine or without NVIDIA's driver.
pub fn heap(dirs: &Dirs) -> Option<Heap> {
    let exe = dirs.exe();
    if !exe.is_file() {
        return None;
    }
    let mut larp = clean(&exe, dirs);
    larp.arg("nv-profile");
    // (larp prints its D3D12 runtime line first, on its error output.)
    output(larp)?.lines().find_map(read)
}

/// `larp.exe: profile "…", shader heap 2048 MiB (0x80000000)`, or `larp.exe: … shader heap not set (the driver's
/// 512 MiB)`.
fn read(line: &str) -> Option<Heap> {
    let after = line.trim().strip_prefix("larp.exe:")?.split_once("shader heap ")?.1;
    let mb = if after.starts_with("not set") {
        DRIVER_MB
    } else {
        after.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()?
    };
    Some(Heap { mb, ours: line.contains(PROFILE) })
}

/// Sets the heap to `mb` MiB, or deletes larp's profile when `None`. Windows asks the player first.
pub fn change(dirs: &Dirs, mb: Option<u32>) -> Result<String, String> {
    let arguments = match mb {
        Some(mb) => format!("nv-profile --mb {mb}"),
        None => "nv-profile --remove".to_owned(),
    };
    match win::as_administrator(&dirs.exe(), &arguments) {
        Ok(0) => Ok(match mb {
            Some(mb) => tf("The shader heap is {} MiB now. It counts from the next start.", &[&mb.to_string()]),
            None => t("The driver's own shader heap is back."),
        }),
        Ok(code) => Err(tf("larp.exe ended with {}. Nothing was changed.", &[&format!("0x{code:08X}")])),
        Err(ERROR_CANCELLED) => Err(t("Windows was not allowed to. Nothing was changed.")),
        Err(e) => Err(tf("Windows could not start it (error {}).", &[&e.to_string()])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_larp_says() {
        let heap = |mb, ours| Some(Heap { mb, ours });
        assert_eq!(read("larp.exe: in no profile, shader heap not set (the driver's 512 MiB)"), heap(512, false));
        assert_eq!(
            read("larp.exe: profile \"Larp (shader heap)\", shader heap not set (the driver's 512 MiB)"),
            heap(512, true)
        );
        assert_eq!(
            read("larp.exe: profile \"Larp (shader heap)\", shader heap 2048 MiB (0x80000000)"),
            heap(2048, true)
        );
        assert_eq!(read("larp.exe: profile \"Some game\", shader heap 1024 MiB (0x40000000)"), heap(1024, false));
        assert_eq!(read("nvapi64.dll is not on this PC: no NVIDIA driver, nothing to do"), None);
        assert_eq!(read("larp.exe: profile \"x\", shader heap ? MiB"), None);
        let pc = |gb: u64| Pc { card: "NVIDIA GeForce RTX 2080 Ti".into(), card_bytes: gb << 30, ..Pc::default() };
        assert!(has(&pc(11)));
        assert_eq!((advised(&pc(11)), advised(&pc(10)), advised(&pc(6))), (2048, 1024, 1024));
    }
}
