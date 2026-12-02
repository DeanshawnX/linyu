use super::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

#[derive(Serialize, Deserialize)]
pub enum IpcCmd {
    Send {
        chat: Uuid,
        text: String,
    },
    Offer {
        chat: Uuid,
        path: PathBuf,
        #[serde(default)]
        caption: String,
    },
    Delete {
        chat: Uuid,
        msg_id: Uuid,
    },
    Clear {
        chat: Uuid,
    },
    Receive {
        card: files::Card,
        sender: Uuid,
        target: Option<PathBuf>,
    },
}

pub struct Server {
    rx: mpsc::Receiver<IpcCmd>,
}

impl Server {
    pub fn start(root: &Path) -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let port = listener.local_addr()?.port();
        fs::write(root.join("ipc.port"), port.to_string())?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_ok() {
                    if let Ok(cmd) = serde_json::from_str::<IpcCmd>(line.trim()) {
                        let _ = tx.send(cmd);
                    }
                }
            }
        });
        Ok(Self { rx })
    }

    pub fn try_recv(&self) -> Option<IpcCmd> {
        self.rx.try_recv().ok()
    }
}

pub fn send_to_main(root: &Path, cmd: &IpcCmd) -> Result<()> {
    let port_str = fs::read_to_string(root.join("ipc.port"))
        .map_err(|_| "未连接到邻语主窗口，请先保持主窗口运行")?;
    let port: u16 = port_str.trim().parse()?;
    let mut stream = TcpStream::connect_timeout(
        &([127, 0, 0, 1], port).into(),
        Duration::from_secs(2),
    )
    .map_err(|_| "邻语主窗口未响应，请确认主窗口处于运行状态")?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let payload = serde_json::to_string(cmd)?;
    writeln!(stream, "{payload}")?;
    stream.flush()?;
    Ok(())
}

pub fn spawn_chat_window(chat_id: Uuid) -> Result<()> {
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe)
        .args(["--chat", &chat_id.to_string()])
        .spawn()?;
    Ok(())
}
