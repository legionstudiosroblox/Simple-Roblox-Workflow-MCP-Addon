use std::path::{Path, PathBuf};
use std::process::Command;

pub fn run_command(program: &str, args: &[&str], cwd: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{} failed: {}", program, stderr.trim()).into());
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
