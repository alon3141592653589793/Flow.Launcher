use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

const PORT: u16 = 52731;

pub struct Guard {
    rx: Receiver<()>,
}

impl Guard {
    /// True when another launch asked this instance to show itself.
    pub fn take(&self) -> bool {
        self.rx.try_recv().is_ok()
    }
}

/// Claims the single-instance port. None means an instance is already running,
/// and it has been asked to show its window.
pub fn claim() -> Option<Guard> {
    match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(listener) => {
            let (tx, rx) = channel();
            thread::spawn(move || {
                for stream in listener.incoming() {
                    if let Ok(mut stream) = stream {
                        let mut buffer = [0u8; 16];
                        let _ = stream.read(&mut buffer);
                        let _ = tx.send(());
                    }
                }
            });
            Some(Guard { rx })
        }
        Err(_) => {
            if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", PORT)) {
                let _ = stream.write_all(b"show");
            }
            None
        }
    }
}
