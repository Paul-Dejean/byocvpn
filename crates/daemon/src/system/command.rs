use std::{
    io::Result as IoResult,
    process::{Command, ExitStatus},
    sync::Arc,
};

#[cfg(test)]
use mockall::automock;

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub status: ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

#[cfg_attr(test, automock)]
pub trait CommandRunner: Send + Sync {
    fn run(&self, program: &str, arguments: &[String]) -> IoResult<CommandOutput>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemCommandRunner;

impl CommandOutput {
    pub fn is_success(&self) -> bool {
        self.status.success()
    }
}

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, arguments: &[String]) -> IoResult<CommandOutput> {
        let output = Command::new(program).args(arguments).output()?;
        Ok(CommandOutput {
            status: output.status,
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

impl<T: CommandRunner + ?Sized> CommandRunner for &T {
    fn run(&self, program: &str, arguments: &[String]) -> IoResult<CommandOutput> {
        (**self).run(program, arguments)
    }
}

impl<T: CommandRunner + ?Sized> CommandRunner for Arc<T> {
    fn run(&self, program: &str, arguments: &[String]) -> IoResult<CommandOutput> {
        (**self).run(program, arguments)
    }
}

pub fn build_arguments(arguments: &[&str]) -> Vec<String> {
    arguments.iter().map(ToString::to_string).collect()
}
