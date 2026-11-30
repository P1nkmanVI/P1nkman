//! Servidor de named pipe somente saída, local, com ACL do usuário atual.

#[cfg(not(windows))]
use std::io;

/// Uma instância do pipe (lado servidor).
pub(crate) struct Pipe {
    #[cfg(windows)]
    h: windows_sys::Win32::Foundation::HANDLE,
}

// O HANDLE é usado só pela thread do pipe.
unsafe impl Send for Pipe {}

#[cfg(windows)]
mod imp {
    use super::Pipe;
    use std::io;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, LocalFree, ERROR_PIPE_CONNECTED, HANDLE, HLOCAL, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::Storage::FileSystem::{WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_OUTBOUND};
    use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// SID do usuário do processo, como texto (S-1-5-21-...).
    fn sid_usuario() -> Option<String> {
        unsafe {
            let mut tok: HANDLE = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) == 0 {
                return None;
            }
            let mut buf = vec![0u8; 256];
            let mut len = 0u32;
            let ok = GetTokenInformation(tok, TokenUser, buf.as_mut_ptr().cast(), buf.len() as u32, &mut len);
            CloseHandle(tok);
            if ok == 0 {
                return None;
            }
            let tu = &*(buf.as_ptr() as *const TOKEN_USER);
            let mut psz: *mut u16 = null_mut();
            if ConvertSidToStringSidW(tu.User.Sid, &mut psz) == 0 || psz.is_null() {
                return None;
            }
            let mut n = 0;
            while *psz.add(n) != 0 {
                n += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(psz, n));
            LocalFree(psz as HLOCAL);
            Some(s)
        }
    }

    /// DACL protegida: só SYSTEM e o próprio usuário. Remotos são recusados pelo modo do pipe.
    pub(crate) fn sddl() -> String {
        match sid_usuario() {
            Some(sid) => format!("D:P(A;;GA;;;SY)(A;;GA;;;{sid})"),
            None => "D:P(A;;GA;;;SY)(A;;GA;;;OW)".to_string(),
        }
    }

    pub(crate) fn criar(nome: &str) -> io::Result<Pipe> {
        unsafe {
            let sddl = wide(&sddl());
            let mut sd: PSECURITY_DESCRIPTOR = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, null_mut()) == 0 {
                return Err(io::Error::last_os_error());
            }
            let sa = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd,
                bInheritHandle: 0,
            };
            let nome_w = wide(nome);
            let h = CreateNamedPipeW(
                nome_w.as_ptr(),
                PIPE_ACCESS_OUTBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                64 * 1024,
                0,
                0,
                &sa,
            );
            let erro = io::Error::last_os_error();
            LocalFree(sd as HLOCAL);
            if h == INVALID_HANDLE_VALUE {
                return Err(erro);
            }
            Ok(Pipe { h })
        }
    }

    impl Pipe {
        /// Bloqueia (na thread do pipe) até um cliente conectar.
        pub(crate) fn aguardar_cliente(&self) -> io::Result<()> {
            unsafe {
                if ConnectNamedPipe(self.h, null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED {
                    Ok(())
                } else {
                    Err(io::Error::last_os_error())
                }
            }
        }

        pub(crate) fn escrever(&self, mut b: &[u8]) -> io::Result<()> {
            while !b.is_empty() {
                let mut n = 0u32;
                let ok = unsafe { WriteFile(self.h, b.as_ptr(), b.len().min(u32::MAX as usize) as u32, &mut n, null_mut()) };
                if ok == 0 {
                    return Err(io::Error::last_os_error());
                }
                b = &b[n as usize..];
            }
            Ok(())
        }

        pub(crate) fn desconectar(&self) {
            unsafe {
                DisconnectNamedPipe(self.h);
            }
        }
    }

    impl Drop for Pipe {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.h);
            }
        }
    }
}

#[cfg(windows)]
pub(crate) use imp::criar;
#[cfg(windows)]
#[allow(unused_imports)]
pub(crate) use imp::sddl;

#[cfg(not(windows))]
pub(crate) fn criar(_nome: &str) -> io::Result<Pipe> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "named pipe só no Windows"))
}
#[cfg(not(windows))]
impl Pipe {
    pub(crate) fn aguardar_cliente(&self) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
    pub(crate) fn escrever(&self, _b: &[u8]) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
    pub(crate) fn desconectar(&self) {}
}

/// Desbloqueia um `aguardar_cliente` pendente abrindo e fechando o pipe como cliente.
pub(crate) fn cutucar(nome: &str) {
    let _ = std::fs::File::open(nome);
}
