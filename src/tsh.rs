use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;

pub fn list_machines() -> io::Result<Vec<String>> {
    let output = Command::new("tsh").args(["ls", "--format=json"]).output()?;

    if !output.status.success() {
        return Err(io::Error::other("tsh ls failed"));
    }

    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(io::Error::other)?;

    let machines = json
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|node| node["spec"]["hostname"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    Ok(machines)
}

pub fn ssh(user: &str, machine: &str) -> io::Error {
    let target = format!("{user}@{machine}");
    Command::new("tsh").args(["ssh", &target]).exec()
}
