//! Background Compose teardown tickets, indexed by subnet lease.
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;

pub(super) type Ticket = (u8, Result<(), String>);
pub(super) type SenderTicket = Sender<Ticket>;

pub(super) fn schedule<'scope, 'env: 'scope>(
    scope: &'scope std::thread::Scope<'scope, 'env>,
    name: String,
    file: PathBuf,
    platform: String,
    subnet: u8,
    sender: SenderTicket,
) {
    let _ = scope.spawn(move || {
        let output = Command::new("docker")
            .args(["compose", "-f"])
            .arg(file)
            .args(["-p", &name, "down", "--volumes", "--remove-orphans"])
            .env("TR_SWARM_HELPER_PLATFORM", platform)
            .env("TR_SWARM_SUBNET", subnet.to_string())
            .output();
        let result = output
            .map_err(|error| error.to_string())
            .and_then(|output| {
                if output.status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "compose down: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ))
                }
            });
        let _ = sender.send((subnet, result));
    });
}
