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

pub fn read_output(program: &str, arguments: &[&str]) -> IoResult<String> {
    let output = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
