use std::{
    io::{Error as IoError, Result as IoResult},
    process::{Command, Stdio},
};

pub fn run_as_root(arguments: &[&str]) -> IoResult<()> {
    let status = Command::new("sudo")
        .arg("-n")
        .args(arguments)
        .stdin(Stdio::null())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(IoError::other(format!(
            "sudo {} exited with {status}",
            arguments.join(" ")
        )))
    }
}

pub fn run_ignoring_failure(program: &str, arguments: &[&str]) {
    drop(
        Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
    );
}
