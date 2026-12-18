//! Send invalidations only. Clients always obtain the facts from the normal read path.
use super::{Result, Workspace};
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::io::Write;
use std::net::TcpStream;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::time::Duration;

pub(super) struct Watch {
    _watcher: Option<RecommendedWatcher>,
    clients: SyncSender<Message>,
}

enum Message {
    Subscribe(TcpStream),
    Changed,
}

impl Watch {
    pub fn start(workspace: &Workspace) -> Self {
        let (clients, changes) = mpsc::sync_channel(32);
        let watcher = listen(workspace, clients.clone())
            .map_err(|e| {
                eprintln!("File notifications unavailable ({e}). Using periodic refresh.");
            })
            .ok();
        std::thread::spawn(move || {
            let mut streams = Vec::new();
            loop {
                let message = match changes.recv_timeout(Duration::from_secs(10)) {
                    Ok(Message::Subscribe(mut client)) => {
                        if streams.len() < 64 && client.write_all(b"data: ready\n\n").is_ok() {
                            streams.push(client);
                        }
                        continue;
                    }
                    Ok(Message::Changed) => b"data: changed\n\n".as_slice(),
                    Err(RecvTimeoutError::Timeout) => b": heartbeat\n\n".as_slice(),
                    Err(RecvTimeoutError::Disconnected) => break,
                };
                streams.retain_mut(|client| client.write_all(message).is_ok());
            }
        });
        Self {
            _watcher: watcher,
            clients,
        }
    }

    pub fn subscribe(&self, stream: &mut TcpStream) -> Result<()> {
        stream.set_write_timeout(Some(Duration::from_millis(300)))?;
        stream.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\
            Cache-Control: no-store\r\nConnection: close\r\n\
            Cross-Origin-Resource-Policy: same-origin\r\n\r\nretry: 2000\n\n",
        )?;
        self.clients
            .try_send(Message::Subscribe(stream.try_clone()?))?;
        Ok(())
    }
}

fn listen(workspace: &Workspace, tx: SyncSender<Message>) -> notify::Result<RecommendedWatcher> {
    let roots = workspace.roots.clone();
    let mut watcher = RecommendedWatcher::new(
        move |event: notify::Result<notify::Event>| {
            let changed = match event {
                Err(_) => true,
                Ok(e) => {
                    e.need_rescan()
                        || (!matches!(e.kind, EventKind::Access(_))
                            && e.paths.iter().any(|p| {
                                roots
                                    .iter()
                                    .any(|root| p.strip_prefix(root).is_ok_and(relevant))
                            }))
                }
            };
            if changed {
                let _ = tx.try_send(Message::Changed);
            }
        },
        Config::default().with_follow_symlinks(false),
    )?;
    for root in &workspace.roots {
        watcher.watch(root, RecursiveMode::Recursive)?;
    }
    Ok(watcher)
}

fn relevant(path: &Path) -> bool {
    if path
        .iter()
        .any(|s| matches!(s.to_str(), Some("target" | ".git" | "node_modules")))
    {
        return false;
    }
    if path.starts_with(".agent-spec")
        && !path.starts_with(".agent-spec/milestones")
        && !path.starts_with(".agent-spec/ael")
    {
        return false;
    }
    matches!(
        path.extension().and_then(|s| s.to_str()),
        None | Some("rs" | "md" | "json" | "toml" | "lock")
    )
}
