//! RAM do próprio processo (Working Set e Private Commit), lida pela thread amostradora.

/// (working_set_mib, private_commit_mib)
#[cfg(windows)]
pub fn ram_processo() -> (Option<f64>, Option<f64>) {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let mut c: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, c.cb) == 0 {
            return (None, None);
        }
        let mib = |b: usize| Some(b as f64 / (1024.0 * 1024.0));
        (mib(c.WorkingSetSize), mib(c.PrivateUsage))
    }
}

#[cfg(not(windows))]
pub fn ram_processo() -> (Option<f64>, Option<f64>) {
    (None, None)
}

#[cfg(test)]
mod testes {
    #[test]
    #[cfg(windows)]
    fn le_ram_do_processo() {
        let (ws, commit) = super::ram_processo();
        assert!(ws.unwrap() > 0.5);
        assert!(commit.unwrap() > 0.5);
    }
}
