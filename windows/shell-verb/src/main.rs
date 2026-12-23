// SPDX-License-Identifier: GPL-3.0-only

//! planche-contact-verb — the link between File Explorer's context
//! menu and the graphical application.
//!
//! Usage:
//!   planche-contact-verb.exe -Embedding     started by COM: serve one command
//!   planche-contact-verb.exe --register     add the menu entries (current user)
//!   planche-contact-verb.exe --unregister   remove them
//!   planche-contact-verb.exe --register-package [--restart-explorer]
//!       Windows 11: register the package of the first-level entry (exit
//!       code 0), whose certificate must be trusted; 2: not applicable
//!       (Windows 10, no package); 1: failed
//!   planche-contact-verb.exe --unregister-package   remove that package
//!   planche-contact-verb.exe --certificate-trusted  whether the certificate
//!       of the package is trusted: 0 yes, 3 no, 2 not applicable, 1 failed
//!   planche-contact-verb.exe --trust-certificate    trust it (run by the
//!       installer as administrator)
//!   planche-contact-verb.exe PATH...        open the application on these paths
//!
//! The program has no window and no console; failures are appended to
//! `planche-contact-verb.log` in the user's temporary folder.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn run() -> i32 {
    use planche_contact_verb::package::{self, Registration};
    use planche_contact_verb::{com, labels, launch, log, registry};
    use windows::Win32::Globalization::GetUserDefaultUILanguage;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = args.first().map(|a| a.to_ascii_lowercase());
    let outcome: Result<(), String> = match first.as_deref() {
        Some("-embedding") | Some("/embedding") => com::serve().map_err(|e| e.to_string()),
        Some("--register") => {
            // SAFETY: plain call without arguments.
            let language = unsafe { GetUserDefaultUILanguage() };
            registry::register(labels::menu_label(language)).map_err(|e| e.to_string())
        }
        Some("--unregister") => registry::unregister().map_err(|e| e.to_string()),
        Some("--register-package") => match package::register() {
            Ok(Registration::NotApplicable) => return 2,
            Ok(Registration::Registered) => {
                if args.iter().any(|a| a.eq_ignore_ascii_case("--restart-explorer")) {
                    if let Err(e) = package::restart_explorer() {
                        log(&format!("--register-package: {e}"));
                    }
                }
                Ok(())
            }
            Err(e) => Err(e),
        },
        Some("--unregister-package") => package::unregister(),
        Some("--certificate-trusted") => match package::certificate_trusted() {
            Ok(Some(true)) => return 0,
            Ok(Some(false)) => return 3,
            Ok(None) => return 2,
            Err(e) => Err(e),
        },
        Some("--trust-certificate") => package::trust_certificate(),
        Some(_) => launch::launch_app(&args)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        None => Err(
            "no argument (expected -Embedding, --register, --unregister, --register-package, --unregister-package or paths)"
                .into(),
        ),
    };
    match outcome {
        Ok(()) => 0,
        Err(message) => {
            log(&format!("{}: {message}", first.unwrap_or_default()));
            1
        }
    }
}

#[cfg(not(windows))]
fn run() -> i32 {
    eprintln!("planche-contact-verb is a Windows program; build it for a Windows target.");
    1
}

fn main() {
    std::process::exit(run());
}
