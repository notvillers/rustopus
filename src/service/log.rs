use std::{
    ffi::CString,
    path::{Path, PathBuf},
    os::raw::c_char
};

use crate::service::path::get_current_or_root_dir;

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(windows)]
#[allow(unused_imports)]
use std::os::windows::ffi::OsStrExt;

/// This function returns the C string path based on the file system architect
fn path_to_cstring(path: &Path) -> Result<CString, std::ffi::NulError> {
    #[cfg(unix)]
    {
        CString::new(path.as_os_str().as_bytes())
    }
    #[cfg(windows)]
    {
        let s = path.to_str().expect("Non-UTF-8 path are not supported on Windows");
        CString::new(s)
    }
}

unsafe extern "C" {
    fn append_to_file_c(filename: *const c_char, string_to_append: *const c_char) -> i32;
    fn get_datetime_str_c(buffer: *mut c_char, size: usize) -> usize;
    fn get_date_str_c(buffer: *mut c_char, size: usize) -> usize;
}


/// Calls one of the C date formatters with a buffer of this call's own: the
/// server logs from several worker threads at once, so the text must not live
/// in a buffer they share. The C side returns how many bytes it wrote.
fn c_time_str(format: unsafe extern "C" fn(*mut c_char, usize) -> usize) -> String {
    let mut buffer = [0u8; 32];
    let written = unsafe { format(buffer.as_mut_ptr().cast(), buffer.len()) };
    match buffer.get(..written).map(std::str::from_utf8) {
        Some(Ok(text)) if !text.is_empty() => text.to_string(),
        _ => "unknown".to_string()
    }
}


/// This function gets datetime string from C function
fn get_datetime_str() -> String {
    c_time_str(get_datetime_str_c)
}


/// This function gets date string from C function
fn get_date_str() -> String {
    c_time_str(get_date_str_c)
}


/// `AppendFile` enum
enum AppendFileError {
    Open,
    Write,
    NewLine,
    Unknown(i32)
}


/// This function append string to a file's content
fn append_to_file(path: &PathBuf, content: &str) -> Result<(), AppendFileError> {
    let c_path = match path_to_cstring(path) {
        Ok(csstring) => csstring,
        Err(error) => {
            println!("Error while searching for path {:#?}, error: '{}'", path, error);
            return Err(AppendFileError::Open);
        }
    };

    let c_content = match CString::new(content) {
        Ok(csstring) => csstring,
        Err(error) => {
            println!("Content contained interior null byte, error {}", error);
            return Err(AppendFileError::Write)
        }
    };

    unsafe {
        match append_to_file_c(c_path.as_ptr(), c_content.as_ptr()) {
            0 => Ok(()),
            1 => Err(AppendFileError::Open),
            2 => Err(AppendFileError::Write),
            3 => Err(AppendFileError::NewLine),
            error => Err(AppendFileError::Unknown(error))
        }
    }
}


/// `LogType` enum
enum LogType {
    Ok,
    Error
}


/// This functions handles log content based on the given `LogType` enum
fn log_handler<S: AsRef<str>>(message: S, log_type: Option<LogType>) {
    let error_prefix: String = if let LogType::Error = log_type.as_ref().unwrap_or(&LogType::Ok) {
        "ERROR: ".into()
    } else {
        "".into()
    };

    let content = format!("[{}] {}{}", get_datetime_str(), error_prefix, message.as_ref());

    if let LogType::Error = log_type.unwrap_or(LogType::Ok) {
        eprintln!("{}", content)
    } else {
        println!("{}", content)
    };

    let log_dir = get_current_or_root_dir().join("log");
    if !log_dir.exists()
        && let Err(e) = std::fs::create_dir_all(&log_dir) {
            println!("Failed to create log directory '{}', content '{}', error '{}'", log_dir.to_string_lossy(), content, e);
            return
    }

    let file_path = log_dir.join(format!("{}.log", get_date_str()));

    if let Err(error) = append_to_file(&file_path, &content) {
        match error {
            AppendFileError::Open => eprintln!("Error opening '{:#?}'", file_path),
            AppendFileError::Write => eprintln!("Error writing '{:#?}'", file_path),
            AppendFileError::NewLine => eprintln!("Error adding new line '{:#?}'", file_path),
            AppendFileError::Unknown(e) => eprintln!("General error while appending '{:#?}': {}", file_path, e)
        }
    }
}


/// This function logs as not an error
pub fn logger<S: AsRef<str>>(message: S) {
    log_handler(message, None);
}


/// This function logs as an error
pub fn elogger<S: AsRef<str>>(message: S) {
    log_handler(message, Some(LogType::Error));
}


/// This function logs with ip address based on `LogType`
fn log_with_ip_handle<S: AsRef<str>>(ip_address: &str, message: S, log_type: Option<LogType>) {
    if let LogType::Error = log_type.unwrap_or(LogType::Ok) {
        elogger(format!("|{}| {}", ip_address, message.as_ref()));
        return;
    }
    logger(format!("|{}| {}", ip_address, message.as_ref()))
}


/// This function logs with ip as not an error
pub fn log_with_ip<S: AsRef<str>>(ip_address: &str, message: S) {
    log_with_ip_handle(ip_address, message.as_ref(), None);
}


/// This function logs with ip as an error
pub fn elog_with_ip<S: AsRef<str>>(ip_address: &str, message: S) {
    log_with_ip_handle(ip_address, message, Some(LogType::Error));
}


/// This function logs with ip address and uuid based on `LogType`
fn log_with_ip_uuid_handle<S: AsRef<str>>(ip_address: &str, uuid: &str, message: S, log_type: Option<LogType>) {
    if let LogType::Error = log_type.unwrap_or(LogType::Ok) {
        elog_with_ip(ip_address, format!("{}: {}", uuid, message.as_ref()));
        return;
    }
    log_with_ip(ip_address, format!("{}: {}", uuid, message.as_ref()))
}


/// This function logs with ip address and uuid as not an error
pub fn log_with_ip_uuid<S: AsRef<str>>(ip_address: &str, uuid: &str, message: S) {
    log_with_ip_uuid_handle(ip_address, uuid, message, None);
}


/// This function logs with ip address and uuid as an error
pub fn elog_with_ip_uuid<S: AsRef<str>>(ip_address: &str, uuid: &str, message: S) {
    log_with_ip_uuid_handle(ip_address, uuid, message, Some(LogType::Error));
}


#[cfg(test)]
mod tests {
    use super::{get_date_str, get_datetime_str};

    /// The C formatters are called from many worker threads at once; each call
    /// must still come back whole and well-formed.
    #[test]
    fn c_timestamps_stay_whole_across_threads() {
        let shape = |text: &str, pattern: &str| {
            text.len() == pattern.len()
                && text.chars().zip(pattern.chars()).all(|(c, p)| if p == 'd' { c.is_ascii_digit() } else { c == p })
        };
        let threads: Vec<_> = (0..16)
            .map(|_| std::thread::spawn(|| (0..2000).map(|_| (get_datetime_str(), get_date_str())).collect::<Vec<_>>()))
            .collect();
        for thread in threads {
            for (datetime, date) in thread.join().expect("thread") {
                assert!(shape(&datetime, "dddd.dd.dd dd:dd:dd"), "datetime {datetime:?}");
                assert!(shape(&date, "dddd.dd.dd"), "date {date:?}");
            }
        }
    }
}
