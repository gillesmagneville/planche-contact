// SPDX-License-Identifier: GPL-3.0-only

//! The sparse package that puts "Open in Planche-Contact" on the first level
//! of the Windows 11 menu (its DLL is `shell-menu/`): registered for the
//! current user at installation, removed at uninstallation.
//!
//! Windows refuses a menu handler in an unsigned package (0x80073D2B), and
//! accepts a self-signed one only once its certificate is among the trusted
//! people of the machine: `trust_certificate` puts it there, in a copy of
//! this program started as administrator (one request, once per version).
//! The private key of that certificate was thrown away when the package was
//! built (`tools/build-menu-package.ps1`), so trusting it lets in this
//! package and nothing else. The certificate stays after uninstallation
//! (removing it would ask for the rights again); the next installation
//! replaces it.
//!
//! This was a PowerShell script started hidden by the installer; antivirus
//! programs (Firefox asks Microsoft Defender about each download) take that
//! for the habits of malware.

/// Name of the package (its `Identity Name`, shell-menu/packaging/).
pub const PACKAGE_NAME: &str = "PlancheContact.ExplorerMenu";

/// The package and its certificate, installed next to this program.
pub const PACKAGE_FILE: &str = "planche-contact-menu.msix";
pub const CERTIFICATE_FILE: &str = "planche-contact-menu.cer";

/// Simple name of the subject of the certificate, the publisher of the
/// package (`CN=Planche-Contact`): certificates of earlier versions are
/// recognised by it, self-signed.
pub const CERTIFICATE_NAME: &str = "Planche-Contact";

/// First build of Windows 11, whose menu shows the entries of packages.
pub const FIRST_WINDOWS_11_BUILD: u32 = 22000;

/// What `register` can say besides an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    Registered,
    /// Windows 10, or an installation without the package: the classic
    /// entry applies.
    NotApplicable,
}

/// A `file:` URI for an absolute Windows path, as the deployment service
/// takes it: `C:\Users\Zoé\x y.msix` → `file:///C:/Users/Zo%C3%A9/x%20y.msix`.
pub fn file_uri(path: &str) -> String {
    let mut uri = String::from("file:///");
    for byte in path.replace('\\', "/").bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                uri.push(byte as char)
            }
            _ => uri.push_str(&format!("%{byte:02X}")),
        }
    }
    uri
}

#[cfg(windows)]
pub use windows_impl::{register, restart_explorer, trust_certificate, unregister};

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::path::{Path, PathBuf};

    use windows::core::{HSTRING, PCWSTR, PWSTR};
    use windows::Foundation::Uri;
    use windows::Management::Deployment::{AddPackageOptions, PackageManager};
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, ERROR_SUCCESS, WAIT_OBJECT_0};
    use windows::Win32::Security::Cryptography::{
        CertAddCertificateContextToStore, CertCloseStore, CertCreateCertificateContext,
        CertDeleteCertificateFromStore, CertDuplicateCertificateContext,
        CertEnumCertificatesInStore, CertFreeCertificateContext, CertGetNameStringW, CertOpenStore,
        CERT_CONTEXT, CERT_NAME_ISSUER_FLAG, CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_OPEN_STORE_FLAGS,
        CERT_QUERY_ENCODING_TYPE, CERT_STORE_ADD_REPLACE_EXISTING, CERT_STORE_OPEN_EXISTING_FLAG,
        CERT_STORE_PROV_SYSTEM_W, CERT_STORE_READONLY_FLAG, CERT_SYSTEM_STORE_LOCAL_MACHINE,
        HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
    };
    use windows::Win32::System::RestartManager::{
        RmEndSession, RmForceShutdown, RmRegisterResources, RmRestart, RmShutdown,
        RmStartSession, CCH_RM_SESSION_KEY,
    };
    use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    use crate::launch::install_dir;

    type Error = String;

    fn windows_build() -> u32 {
        // RtlGetVersion is not affected by the compatibility manifest.
        #[repr(C)]
        struct OsVersionInfo {
            size: u32,
            major: u32,
            minor: u32,
            build: u32,
            platform: u32,
            csd: [u16; 128],
        }
        #[link(name = "ntdll")]
        extern "system" {
            fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
        }
        let mut info = OsVersionInfo {
            size: std::mem::size_of::<OsVersionInfo>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            csd: [0; 128],
        };
        // SAFETY: a structure of the documented layout, its size filled in.
        if unsafe { RtlGetVersion(&mut info) } == 0 {
            info.build
        } else {
            0
        }
    }

    /// The machine's trusted people.
    struct Store(HCERTSTORE);

    impl Store {
        fn open(read_only: bool) -> Result<Store, Error> {
            let name = HSTRING::from("TrustedPeople");
            let mut flags = CERT_SYSTEM_STORE_LOCAL_MACHINE | CERT_STORE_OPEN_EXISTING_FLAG.0;
            if read_only {
                flags |= CERT_STORE_READONLY_FLAG.0;
            }
            // SAFETY: the name lives for the duration of the call.
            unsafe {
                CertOpenStore(
                    CERT_STORE_PROV_SYSTEM_W,
                    CERT_QUERY_ENCODING_TYPE(0),
                    None,
                    CERT_OPEN_STORE_FLAGS(flags),
                    Some(name.as_ptr() as *const _),
                )
            }
            .map(Store)
            .map_err(|e| format!("cannot open the trusted people of the machine: {e}"))
        }

        /// Calls `visit` on each certificate of the store.
        fn each(&self, mut visit: impl FnMut(*const CERT_CONTEXT)) {
            let mut previous: Option<*const CERT_CONTEXT> = None;
            loop {
                // SAFETY: `previous` was returned by the previous call (and is
                // freed by this one), on this open store.
                let current = unsafe { CertEnumCertificatesInStore(self.0, previous) };
                if current.is_null() {
                    break;
                }
                visit(current);
                previous = Some(current);
            }
        }
    }

    impl Drop for Store {
        fn drop(&mut self) {
            // SAFETY: a store opened by `open`.
            let _ = unsafe { CertCloseStore(Some(self.0), 0) };
        }
    }

    /// The encoded bytes of a certificate.
    fn encoded(context: *const CERT_CONTEXT) -> &'static [u8] {
        // SAFETY: a valid context, whose encoding lives as long as it does;
        // the slice is only compared before the context is released.
        unsafe { std::slice::from_raw_parts((*context).pbCertEncoded, (*context).cbCertEncoded as usize) }
    }

    fn simple_name(context: *const CERT_CONTEXT, issuer: bool) -> String {
        let flags = if issuer { CERT_NAME_ISSUER_FLAG } else { 0 };
        let mut buffer = [0u16; 256];
        // SAFETY: a valid context; the buffer outlives the call.
        let length = unsafe {
            CertGetNameStringW(context, CERT_NAME_SIMPLE_DISPLAY_TYPE, flags, None, Some(&mut buffer))
        } as usize;
        String::from_utf16_lossy(&buffer[..length.saturating_sub(1)])
    }

    fn certificate_bytes(dir: &Path) -> Result<Vec<u8>, Error> {
        let path = dir.join(CERTIFICATE_FILE);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn is_trusted(certificate: &[u8]) -> Result<bool, Error> {
        let store = Store::open(true)?;
        let mut found = false;
        store.each(|context| found |= encoded(context) == certificate);
        Ok(found)
    }

    /// Puts the certificate of the package among the trusted people of the
    /// machine, and takes out those of earlier versions. Needs administrator
    /// rights: run by `register` in an elevated copy of this program.
    pub fn trust_certificate() -> Result<(), Error> {
        let dir = install_dir().map_err(|e| e.to_string())?;
        let certificate = certificate_bytes(&dir)?;
        let store = Store::open(false)?;

        let mut earlier = Vec::new();
        store.each(|context| {
            if encoded(context) != certificate
                && simple_name(context, false) == CERTIFICATE_NAME
                && simple_name(context, true) == CERTIFICATE_NAME
            {
                // SAFETY: a valid context, duplicated to outlive the enumeration.
                earlier.push(unsafe { CertDuplicateCertificateContext(Some(context)) });
            }
        });
        for context in earlier {
            // SAFETY: a duplicated context, which the call releases.
            let _ = unsafe { CertDeleteCertificateFromStore(context) };
        }

        // SAFETY: the bytes outlive the call; the context is released below.
        unsafe {
            let context = CertCreateCertificateContext(
                CERT_QUERY_ENCODING_TYPE(X509_ASN_ENCODING.0 | PKCS_7_ASN_ENCODING.0),
                &certificate,
            );
            if context.is_null() {
                return Err(format!("{CERTIFICATE_FILE} is not a certificate"));
            }
            let added = CertAddCertificateContextToStore(
                Some(store.0),
                context,
                CERT_STORE_ADD_REPLACE_EXISTING,
                None,
            );
            let _ = CertFreeCertificateContext(Some(context));
            added.map_err(|e| format!("cannot add the certificate: {e}"))
        }
    }

    /// Runs `--trust-certificate` in a copy of this program started as
    /// administrator: Windows asks the user.
    fn trust_certificate_as_administrator() -> Result<(), Error> {
        let exe = HSTRING::from(std::env::current_exe().map_err(|e| e.to_string())?.as_os_str());
        let verb = HSTRING::from("runas");
        let parameters = HSTRING::from("--trust-certificate");
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(exe.as_ptr()),
            lpParameters: PCWSTR(parameters.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        // SAFETY: the strings outlive the call; the process handle is closed below.
        unsafe {
            if let Err(e) = ShellExecuteExW(&mut info) {
                return Err(if e.code() == ERROR_CANCELLED.to_hresult() {
                    "the administrator rights were refused".to_string()
                } else {
                    format!("cannot start as administrator: {e}")
                });
            }
            let mut code = 1u32;
            let waited = WaitForSingleObject(info.hProcess, INFINITE);
            let read = GetExitCodeProcess(info.hProcess, &mut code);
            let _ = CloseHandle(info.hProcess);
            if waited != WAIT_OBJECT_0 || read.is_err() || code != 0 {
                return Err(format!(
                    "trusting the certificate of the menu package failed ({code})"
                ));
            }
        }
        Ok(())
    }

    /// Full names of the registered versions of the package, for this user.
    fn registered(manager: &PackageManager) -> Result<Vec<HSTRING>, Error> {
        let mut names = Vec::new();
        let packages = manager
            .FindPackagesByUserSecurityId(&HSTRING::new())
            .map_err(|e| format!("cannot list the packages: {e}"))?;
        for package in packages {
            let Ok(id) = package.Id() else { continue };
            if id.Name().map(|n| n == PACKAGE_NAME).unwrap_or(false) {
                if let Ok(full) = id.FullName() {
                    names.push(full);
                }
            }
        }
        Ok(names)
    }

    fn remove_all(manager: &PackageManager) -> Result<(), Error> {
        for name in registered(manager)? {
            let result = manager
                .RemovePackageAsync(&name)
                .and_then(|operation| operation.join())
                .map_err(|e| format!("cannot remove {name}: {e}"))?;
            let code = result.ExtendedErrorCode().map(|c| c.0).unwrap_or(0);
            if code < 0 {
                let text = result.ErrorText().unwrap_or_default();
                return Err(format!("cannot remove {name}: {text}"));
            }
        }
        Ok(())
    }

    /// Registers the package for the current user, with the installation
    /// folder as its external location, after trusting its certificate.
    pub fn register() -> Result<Registration, Error> {
        let dir: PathBuf = install_dir().map_err(|e| e.to_string())?;
        let package = dir.join(PACKAGE_FILE);
        if windows_build() < FIRST_WINDOWS_11_BUILD
            || !package.exists()
            || !dir.join(CERTIFICATE_FILE).exists()
        {
            return Ok(Registration::NotApplicable);
        }

        // An earlier version first: should this one fail, none is left
        // beside the classic entry, which the installer then registers.
        let manager = PackageManager::new().map_err(|e| e.to_string())?;
        remove_all(&manager)?;

        if !is_trusted(&certificate_bytes(&dir)?)? {
            trust_certificate_as_administrator()?;
        }

        let options = AddPackageOptions::new().map_err(|e| e.to_string())?;
        let uri = |path: &Path| {
            Uri::CreateUri(&HSTRING::from(file_uri(&path.to_string_lossy())))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        options.SetExternalLocationUri(&uri(&dir)?).map_err(|e| e.to_string())?;
        let result = manager
            .AddPackageByUriAsync(&uri(&package)?, &options)
            .and_then(|operation| operation.join())
            .map_err(|e| format!("cannot register the menu package: {e}"))?;
        let code = result.ExtendedErrorCode().map(|c| c.0).unwrap_or(0);
        if code < 0 {
            let text = result.ErrorText().unwrap_or_default();
            return Err(format!("cannot register the menu package ({code:#010X}): {text}"));
        }
        if registered(&manager)?.is_empty() {
            return Err("the menu package is not registered after its installation".into());
        }
        Ok(Registration::Registered)
    }

    /// Removes the package, for the current user.
    pub fn unregister() -> Result<(), Error> {
        let manager = PackageManager::new().map_err(|e| e.to_string())?;
        remove_all(&manager)
    }

    /// Restarts File Explorer, through the Restart Manager (as installers
    /// do), so that the new entry shows at once.
    pub fn restart_explorer() -> Result<(), Error> {
        let mut windows_dir = [0u16; 260];
        // SAFETY: the buffer outlives the call.
        let length = unsafe { GetWindowsDirectoryW(Some(&mut windows_dir)) } as usize;
        if length == 0 || length >= windows_dir.len() {
            return Err("cannot find the Windows folder".into());
        }
        let explorer = HSTRING::from(
            Path::new(&String::from_utf16_lossy(&windows_dir[..length]))
                .join("explorer.exe")
                .as_os_str(),
        );
        let mut session = 0u32;
        let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
        // SAFETY: the buffers and the name outlive the calls; the session is
        // ended below.
        unsafe {
            let started = RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr()));
            if started != ERROR_SUCCESS {
                return Err(format!("cannot start a Restart Manager session ({})", started.0));
            }
            let mut outcome = RmRegisterResources(session, Some(&[PCWSTR(explorer.as_ptr())]), None, None);
            if outcome == ERROR_SUCCESS {
                outcome = RmShutdown(session, RmForceShutdown.0 as u32, None);
            }
            if outcome == ERROR_SUCCESS {
                outcome = RmRestart(session, None, None);
            }
            let _ = RmEndSession(session);
            if outcome != ERROR_SUCCESS {
                return Err(format!("cannot restart File Explorer ({})", outcome.0));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uris() {
        assert_eq!(
            file_uri(r"C:\Users\Zoé\AppData\Local\Programs\Planche-Contact\x y.msix"),
            "file:///C:/Users/Zo%C3%A9/AppData/Local/Programs/Planche-Contact/x%20y.msix"
        );
        assert_eq!(file_uri(r"D:\a#b%c"), "file:///D:/a%23b%25c");
    }
}
