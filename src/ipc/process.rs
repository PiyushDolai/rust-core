use std::process::{Command, Stdio};
use anyhow::Result;

pub fn run_process(binary: &str, input: &str) -> Result<String> {
    let output = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?
        .wait_with_output()?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}