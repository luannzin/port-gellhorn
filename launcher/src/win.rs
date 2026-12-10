//! What the launcher asks of Windows. Nothing here changes a setting. (`as_administrator` starts a program that may,
//! once the player has said yes to Windows.)

use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HANDLE, INVALID_HANDLE_VALUE, SYSTEMTIME,
};
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
use windows_sys::Win32::Security::Cryptography::{CERT_NAME_ATTR_TYPE, CertGetNameStringW};
use windows_sys::Win32::Security::WinTrust::*;
use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::SystemInformation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::Shell::{
    BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, ILFree, IsUserAnAdmin, SEE_MASK_NOASYNC,
    SEE_MASK_NOCLOSEPROCESS, SHBrowseForFolderW, SHELLEXECUTEINFOW, SHGetPathFromIDListW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_ref().encode_wide().chain([0]).collect()
}

fn narrow(text: &[u16]) -> String {
    let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// A value under HKEY_LOCAL_MACHINE, as its bytes.
fn registry(key: &str, name: &str) -> Option<Vec<u8>> {
    let (key, name) = (wide(key), wide(name));
    let mut data = vec![0u8; 1024];
    let mut size = data.len() as u32;
    let done = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_ANY,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    data.truncate(size as usize);
    (done == 0).then_some(data)
}

pub fn registry_text(key: &str, name: &str) -> Option<String> {
    let data = registry(key, name)?;
    let text: Vec<u16> = data.as_chunks().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    Some(narrow(&text).trim().to_owned())
}

pub fn registry_number(key: &str, name: &str) -> Option<u64> {
    registry(key, name)?.first_chunk::<8>().map(|b| u64::from_le_bytes(*b))
}

pub struct Memory {
    pub total: u64,
    pub free: u64,
    pub page_file: u64,
}

pub fn memory() -> Memory {
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    unsafe { GlobalMemoryStatusEx(&mut m) };
    // Windows counts the memory itself into this number.
    Memory { total: m.ullTotalPhys, free: m.ullAvailPhys, page_file: m.ullTotalPageFile.saturating_sub(m.ullTotalPhys) }
}

/// Free bytes on the drive of `path`, which may not be there yet.
pub fn disk_free(path: &Path) -> u64 {
    let there = path.ancestors().find(|p| p.exists()).unwrap_or(path);
    let mut free = 0;
    unsafe { GetDiskFreeSpaceExW(wide(there).as_ptr(), &mut free, null_mut(), null_mut()) };
    free
}

/// Whether the drive of `path` is another computer's, shared over the network.
pub fn remote(path: &Path) -> bool {
    // (DRIVE_REMOTE, which windows-sys keeps with a feature of its own.)
    const DRIVE_REMOTE: u32 = 4;
    let root = path.ancestors().last().unwrap_or(path);
    unsafe { GetDriveTypeW(wide(root).as_ptr()) == DRIVE_REMOTE }
}

pub fn elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// The main monitor's size in pixels as Windows drives it, whatever the size of its text, or nothing.
pub fn screen() -> (u32, u32) {
    let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
    mode.dmSize = size_of::<DEVMODEW>() as u16;
    if unsafe { EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut mode) } == 0 {
        return (0, 0);
    }
    (mode.dmPelsWidth, mode.dmPelsHeight)
}

/// Whether Windows is set to show animations.
pub fn motion() -> bool {
    let mut on: windows_sys::core::BOOL = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    on != 0
}

pub fn locale() -> String {
    let mut name = [0u16; 85];
    unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
    narrow(&name)
}

/// The local time as `20261202-140300`.
pub fn stamp() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

/// Every running process: its number and its file name.
fn processes() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            out.push((entry.th32ProcessID, narrow(&entry.szExeFile)));
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    out
}

/// The numbers of the running processes called `name`.
pub fn running(name: &str) -> Vec<u32> {
    processes().into_iter().filter(|(_, n)| n.eq_ignore_ascii_case(name)).map(|(id, _)| id).collect()
}

fn with_process<R>(id: u32, rights: u32, f: impl FnOnce(HANDLE) -> R) -> Option<R> {
    unsafe {
        let process = OpenProcess(rights, 0, id);
        if process.is_null() {
            return None;
        }
        let out = f(process);
        CloseHandle(process);
        Some(out)
    }
}

/// The programs that use the most memory: name and bytes, processes of one name added up.
pub fn biggest(count: usize) -> Vec<(String, u64)> {
    let mut sum = std::collections::BTreeMap::<String, u64>::new();
    for (id, name) in processes() {
        let bytes = with_process(id, PROCESS_QUERY_LIMITED_INFORMATION, |p| unsafe {
            let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
            m.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            K32GetProcessMemoryInfo(p, &mut m, m.cb);
            m.WorkingSetSize as u64
        });
        *sum.entry(name).or_default() += bytes.unwrap_or(0);
    }
    let mut all: Vec<_> = sum.into_iter().collect();
    all.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    all.truncate(count);
    all
}

/// How long process `id` has run, in seconds.
pub fn age(id: u32) -> Option<u64> {
    with_process(id, PROCESS_QUERY_LIMITED_INFORMATION, |p| unsafe {
        let mut times: [FILETIME; 5] = std::mem::zeroed();
        let [start, exit, kernel, user, now] = &mut times;
        GetProcessTimes(p, start, exit, kernel, user);
        GetSystemTimeAsFileTime(now);
        let ticks = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        ticks(now).saturating_sub(ticks(start)) / 10_000_000
    })
}

pub fn end(id: u32) -> bool {
    with_process(id, PROCESS_TERMINATE, |p| unsafe { TerminateProcess(p, 1) != 0 }).unwrap_or(false)
}

/// A group of processes that ends when the launcher ends, or when told to.
pub struct Group(HANDLE);

unsafe impl Send for Group {}
unsafe impl Sync for Group {}

impl Group {
    pub fn new() -> Group {
        unsafe {
            let job = CreateJobObjectW(null(), null());
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size);
            Group(job)
        }
    }

    pub fn add(&self, child: &Child) {
        unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle().cast()) };
    }

    pub fn end(&self) {
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// True for the first process that asks with this name. Held until the process ends.
pub fn first_with(name: &str) -> bool {
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide(name).as_ptr());
        let first = !mutex.is_null() && GetLastError() != ERROR_ALREADY_EXISTS;
        if !first {
            CloseHandle(mutex);
        }
        first
    }
}

/// Brings the window with this title to the front.
pub fn show_window(title: &str) {
    unsafe {
        let window = FindWindowW(null(), wide(title).as_ptr());
        if !window.is_null() {
            ShowWindow(window, SW_RESTORE);
            SetForegroundWindow(window);
        }
    }
}

/// So that what is printed shows in the terminal the launcher was started from.
pub fn use_terminal() {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

/// Starts `program` as administrator with no window, once Windows has asked the player, and waits for it to end.
/// Its exit code, or Windows' error code: `ERROR_CANCELLED` when the player said no.
pub fn as_administrator(program: &Path, arguments: &str) -> Result<u32, u32> {
    shell_run("runas", program, arguments)
}

/// Starts `program` the way Explorer does with `verb`, with no window, and waits for it to end.
fn shell_run(verb: &str, program: &Path, arguments: &str) -> Result<u32, u32> {
    let (verb, file, arguments) = (wide(verb), wide(program), wide(arguments));
    let folder = program.parent().map(wide);
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = arguments.as_ptr();
    info.lpDirectory = folder.as_ref().map_or(null(), |f| f.as_ptr());
    info.nShow = SW_HIDE;
    unsafe {
        if ShellExecuteExW(&mut info) == 0 {
            return Err(GetLastError());
        }
        if info.hProcess.is_null() {
            return Err(0);
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1;
        GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        Ok(code)
    }
}

/// Opens a folder, or one of the addresses fixed in the source, the way Explorer does.
pub fn open(what: impl AsRef<std::ffi::OsStr>) {
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| r"C:\Windows".into());
    let _ = std::process::Command::new(windows.join("explorer.exe")).arg(what).spawn();
}

/// Windows' own window to pick a file. `save`: a name for a new one. It stops the thread that asks, so it is called
/// on one of its own.
pub fn pick(title: &str, filter: &str, name: &str, save: bool) -> Option<PathBuf> {
    let mut file = [0u16; 2048];
    for (to, from) in file.iter_mut().zip(wide(name)) {
        *to = from;
    }
    // Pairs of words, each ended with a zero, and one more at the end.
    let filter: Vec<u16> = wide(filter.replace('|', "\0")).into_iter().chain([0]).collect();
    let title = wide(title);
    let mut ask: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ask.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ask.lpstrFilter = filter.as_ptr();
    ask.lpstrFile = file.as_mut_ptr();
    ask.nMaxFile = file.len() as u32;
    ask.lpstrTitle = title.as_ptr();
    ask.Flags = OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY;
    let picked = unsafe {
        if save {
            ask.Flags |= OFN_OVERWRITEPROMPT;
            GetSaveFileNameW(&mut ask)
        } else {
            ask.Flags |= OFN_FILEMUSTEXIST;
            GetOpenFileNameW(&mut ask)
        }
    };
    (picked != 0).then(|| PathBuf::from(narrow(&file)))
}

/// Windows' own window to pick a folder, with a button that makes a new one. Like `pick`, on a thread of its own.
pub fn pick_folder(title: &str) -> Option<PathBuf> {
    let title = wide(title);
    let (mut name, mut path) = ([0u16; 260], [0u16; 260]);
    let mut ask: BROWSEINFOW = unsafe { std::mem::zeroed() };
    ask.pszDisplayName = name.as_mut_ptr();
    ask.lpszTitle = title.as_ptr();
    ask.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
    unsafe {
        // The window with the button for a new folder needs COM on this thread.
        let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let list = SHBrowseForFolderW(&ask);
        let good = !list.is_null() && SHGetPathFromIDListW(list, path.as_mut_ptr()) != 0;
        if !list.is_null() {
            ILFree(list);
        }
        if com {
            CoUninitialize();
        }
        good.then(|| PathBuf::from(narrow(&path)))
    }
}

/// The organization in the certificate that signed `file`, when Windows finds the signature good.
pub fn signer(file: &Path) -> Option<String> {
    let path = wide(file);
    unsafe {
        let mut info: WINTRUST_FILE_INFO = std::mem::zeroed();
        info.cbStruct = size_of::<WINTRUST_FILE_INFO>() as u32;
        info.pcwszFilePath = path.as_ptr();
        let mut data: WINTRUST_DATA = std::mem::zeroed();
        data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous.pFile = &mut info;
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        // Nothing is asked over the network for this.
        data.dwProvFlags = WTD_CACHE_ONLY_URL_RETRIEVAL;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let good = WinVerifyTrust(null_mut(), &mut action, (&raw mut data).cast()) == 0;
        let name = if good { organization(data.hWVTStateData) } else { None };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(null_mut(), &mut action, (&raw mut data).cast());
        name
    }
}

unsafe fn organization(state: HANDLE) -> Option<String> {
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        let signer = if provider.is_null() { null_mut() } else { WTHelperGetProvSignerFromChain(provider, 0, 0, 0) };
        let cert = if signer.is_null() { null_mut() } else { WTHelperGetProvCertFromChain(signer, 0) };
        if cert.is_null() {
            return None;
        }
        // The O= part of the name.
        let kind = c"2.5.4.10";
        let mut name = [0u16; 256];
        let size = name.len() as u32;
        CertGetNameStringW((*cert).pCert, CERT_NAME_ATTR_TYPE, 0, kind.as_ptr().cast(), name.as_mut_ptr(), size);
        Some(narrow(&name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_answers() {
        let m = memory();
        assert!(m.total > m.free && m.free > 0);
        assert!(disk_free(Path::new(r"C:\not\there")) > 0);
        assert!(!remote(Path::new(r"C:\not\there")));
        assert!(registry_text(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber").is_some());
        assert!(registry_text(r"SOFTWARE\Microsoft", "no such value").is_none());
        assert!(age(std::process::id()).unwrap() < 3600);
        let here = std::env::current_exe().unwrap();
        assert!(running(&here.file_name().unwrap().to_string_lossy()).contains(&std::process::id()));
        assert_eq!(biggest(3).len(), 3);
    }

    /// `as_administrator` without the administrator: started the same way, waited for, its exit code back.
    #[test]
    fn a_program_started_by_the_shell_is_waited_for() {
        let cmd =
            std::env::var_os("ComSpec").map(PathBuf::from).unwrap_or_else(|| r"C:\Windows\System32\cmd.exe".into());
        // (A missing program would show Windows' own message and wait for it: the button runs only a larp.exe that
        // has just answered.)
        assert_eq!(shell_run("open", &cmd, "/c exit 3"), Ok(3));
    }

    #[test]
    fn only_a_signed_file_has_a_signer() {
        // An installed program of Microsoft's with the signature in the file itself.
        let signed = Path::new(r"C:\Windows\explorer.exe");
        if signed.exists() {
            assert!(signer(signed).is_some_and(|o| o.starts_with("Microsoft")), "{:?}", signer(signed));
        }
        assert_eq!(signer(&std::env::current_exe().unwrap()), None);
        // A changed byte breaks it.
        let mut bytes = std::fs::read(signed).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        let copy = std::env::temp_dir().join(format!("port-gellhorn-signed-{}.exe", std::process::id()));
        std::fs::write(&copy, bytes).unwrap();
        assert_eq!(signer(&copy), None);
        std::fs::remove_file(copy).unwrap();
    }
}
