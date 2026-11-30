#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
#[cfg(windows)]
use std::os::windows::process::ExitStatusExt;
use std::{
    collections::BTreeMap,
    io::{Error as IoError, ErrorKind, Result as IoResult},
    process::ExitStatus,
    sync::{Mutex, PoisonError},
};

use mockall::{Sequence, predicate::function};

use super::{
    command::{CommandOutput, MockCommandRunner},
    files::FileSystem,
};

#[derive(Debug, Default)]
pub struct InMemoryFileSystem {
    files: Mutex<BTreeMap<String, String>>,
}

impl InMemoryFileSystem {
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_file(self, path: &str, content: &str) -> Self {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_string(), content.to_string());
        self
    }

    pub fn content_of(&self, path: &str) -> Option<String> {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(path)
            .cloned()
    }
}

impl FileSystem for InMemoryFileSystem {
    fn read_to_string(&self, path: &str) -> IoResult<String> {
        self.content_of(path)
            .ok_or_else(|| IoError::new(ErrorKind::NotFound, format!("{path} does not exist")))
    }

    fn write(&self, path: &str, content: &str) -> IoResult<()> {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.to_string(), content.to_string());
        Ok(())
    }

    fn remove_file(&self, path: &str) -> IoResult<()> {
        self.files
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(path)
            .map(|_| ())
            .ok_or_else(|| IoError::new(ErrorKind::NotFound, format!("{path} does not exist")))
    }
}

pub fn expect_command(
    runner: &mut MockCommandRunner,
    sequence: &mut Sequence,
    program: &str,
    arguments: &[&str],
    output: CommandOutput,
) {
    let expected_program = program.to_string();
    let expected_arguments: Vec<String> = arguments.iter().map(ToString::to_string).collect();
    runner
        .expect_run()
        .with(
            function(move |actual: &str| actual == expected_program),
            function(move |actual: &[String]| actual == expected_arguments.as_slice()),
        )
        .times(1)
        .in_sequence(sequence)
        .return_once(move |_, _| Ok(output));
}

pub fn successful_output(stdout: &str) -> CommandOutput {
    CommandOutput {
        status: exit_status(0),
        stdout: stdout.to_string(),
        stderr: String::new(),
    }
}

pub fn failed_output(stderr: &str) -> CommandOutput {
    CommandOutput {
        status: exit_status(1),
        stdout: String::new(),
        stderr: stderr.to_string(),
    }
}

#[cfg(unix)]
fn exit_status(code: i32) -> ExitStatus {
    ExitStatus::from_raw(code << 8)
}

#[cfg(windows)]
fn exit_status(code: u32) -> ExitStatus {
    ExitStatus::from_raw(code)
}
