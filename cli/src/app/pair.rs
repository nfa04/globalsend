//! `pair`, `unpair` and `auto-accept`: managing the coupled devices.

use crate::sanitize;
use crate::storage::Repository;
use anyhow::Context;
use localsend::my_devices::pairing::{self, Invite};
use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};
use std::io::Write;

const RESTART_HINT: &str = "A running localsend-cli has to be restarted to use it.";

/// Couples with another device: shows a code, or uses the one given.
pub(super) async fn pair(
    mut storage: Repository,
    code: Option<String>,
    server: Option<String>,
) -> anyhow::Result<()> {
    let identity = storage.identity.clone();
    let (peer, server) = match code {
        Some(code) => {
            let server = pairing::server_of(&code)?;
            println!("Confirm on the other device...");
            let peer = pairing::join(&code, &identity.fingerprint, &identity.alias).await?;
            (peer, server)
        }
        None => {
            let server = server
                .or_else(|| storage.server.clone())
                .or_else(|| storage.my_devices.server().map(str::to_string))
                .context("No server known yet, pass --server or set `server` in config.toml")?;
            let invite = Invite::create(&server, &identity.fingerprint, &identity.alias)
                .await
                .with_context(|| format!("Could not reach the server {server}"))?;
            if let Some(qr) = render_qr(&invite.code) {
                println!("{qr}");
            }
            println!("Scan this with your other device, or run there:\n");
            println!("  localsend-cli pair {}\n", invite.code);
            println!("The code works once and expires in 10 minutes. Waiting...");

            let request = invite.wait().await?;
            let name = sanitize::single_line(&request.name);
            if !confirm(format!("Add {name:?} to your devices? [y/N] ")).await? {
                request.decline().await;
                println!("Declined.");
                return Ok(());
            }
            (request.accept().await, server)
        }
    };

    let name = sanitize::single_line(&peer.name);
    storage.my_devices.add(peer, server)?;
    println!("Added {name:?}. Its files are accepted without asking; to be asked instead:");
    println!("  localsend-cli auto-accept {name:?} off");
    println!("{RESTART_HINT}");
    Ok(())
}

pub(super) fn unpair(mut storage: Repository, name: &str) -> anyhow::Result<()> {
    storage.my_devices.remove(name)?;
    println!("Removed {name:?}.");
    Ok(())
}

pub(super) fn auto_accept(
    mut storage: Repository,
    name: &str,
    auto_accept: bool,
) -> anyhow::Result<()> {
    storage.my_devices.set_auto_accept(name, auto_accept)?;
    match auto_accept {
        true => println!("Files from {name:?} are accepted without asking."),
        false => println!("You are asked before files from {name:?} are received."),
    }
    Ok(())
}

/// The code as a QR code in half-block characters. Colors are swapped so it
/// comes out dark on light in a dark terminal.
fn render_qr(code: &str) -> Option<String> {
    let code = QrCode::with_error_correction_level(code, EcLevel::L).ok()?;
    Some(
        code.render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .build(),
    )
}

async fn confirm(question: String) -> anyhow::Result<bool> {
    print!("{question}");
    std::io::stdout().flush()?;
    let answer = tokio::task::spawn_blocking(|| {
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer).map(|_| answer)
    })
    .await??;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}
