//! "Start with Windows": a value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//!
//! Per user, no administrator rights, and the only persistence this tool creates.

use anyhow::{Context, Result, bail};
use flashlight_win::wide::to_wide;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{PCWSTR, w};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE_NAME: PCWSTR = w!("IconXray");

/// The command stored in the Run key: this executable, quoted, with the silent-tray flag.
fn command() -> Result<String> {
    Ok(format!("{} --tray", legacy_command()?))
}

/// The old command (no flag), still accepted so existing Run entries stay enabled.
fn legacy_command() -> Result<String> {
    let exe = std::env::current_exe().context("locating IconXray executable")?;
    Ok(format!("\"{}\"", exe.display()))
}

fn read() -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut bytes = size_of_val(&buf) as u32;
    // SAFETY: the buffer and its size in bytes are valid for the call.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE_NAME,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let len = (bytes as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// True if the Run entry exists and starts this executable.
pub fn is_enabled() -> bool {
    let Some(stored) = read() else { return false };
    let current = command().ok();
    let legacy = legacy_command().ok();
    current.is_some_and(|cmd| stored.eq_ignore_ascii_case(&cmd))
        || legacy.is_some_and(|cmd| stored.eq_ignore_ascii_case(&cmd))
}

pub fn set(enabled: bool) -> Result<()> {
    if enabled {
        let data = to_wide(&command()?);
        // SAFETY: `data` is a NUL-terminated UTF-16 string; size is in bytes including the terminator.
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE_NAME,
                REG_SZ.0,
                Some(data.as_ptr().cast()),
                (data.len() * 2) as u32,
            )
        };
        if status != ERROR_SUCCESS {
            bail!(
                "writing the Run key failed: {}",
                windows::core::Error::from(status.to_hresult())
            );
        }
    } else {
        // SAFETY: static key and value names.
        let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            bail!(
                "removing the Run key failed: {}",
                windows::core::Error::from(status.to_hresult())
            );
        }
    }
    Ok(())
}
