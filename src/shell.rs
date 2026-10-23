use anyhow::{Result, bail};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

const KEEP: usize = 256 * 1024;

pub enum Out {
    Data(Vec<u8>),
    Exited(u32),
}

#[derive(Default)]
struct State {
    kept: Vec<u8>,
    listeners: Vec<Sender<Out>>,
    exit: Option<u32>,
}

struct Shell {
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
    state: Mutex<State>,
}

#[derive(Default)]
pub struct Shells(Mutex<HashMap<u64, Arc<Shell>>>);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shells {
    pub fn open(&self, number: u64, cwd: &Path) -> Result<()> {
        let mut shells = lock(&self.0);
        if shells
            .get(&number)
            .is_some_and(|s| lock(&s.state).exit.is_none())
        {
            return Ok(());
        }
        let pair = native_pty_system().openpty(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let mut command = CommandBuilder::new(program);
        command.arg("-l");
        command.cwd(cwd);
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        let child = pair.slave.spawn_command(command)?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        let shell = Arc::new(Shell {
            master: Mutex::new(pair.master),
            writer: Mutex::new(writer),
            child: Mutex::new(child),
            state: Mutex::default(),
        });
        shells.insert(number, shell.clone());
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            // The master reports an error rather than EOF once the shell is gone.
            while let Ok(n) = reader.read(&mut buf)
                && n > 0
            {
                let mut state = lock(&shell.state);
                state.kept.extend_from_slice(&buf[..n]);
                if state.kept.len() > KEEP {
                    let cut = state.kept.len() - KEEP;
                    state.kept.drain(..cut);
                }
                state
                    .listeners
                    .retain(|l| l.send(Out::Data(buf[..n].to_vec())).is_ok());
            }
            let code = lock(&shell.child)
                .wait()
                .map_or(1, |status| status.exit_code());
            let mut state = lock(&shell.state);
            state.exit = Some(code);
            for listener in state.listeners.drain(..) {
                let _ = listener.send(Out::Exited(code));
            }
        });
        Ok(())
    }

    // What the shell printed so far arrives first; a shell that has ended sends its exit and stops.
    pub fn attach(&self, number: u64) -> Result<Receiver<Out>> {
        let shell = self.shell(number)?;
        let (tx, rx) = channel();
        let mut state = lock(&shell.state);
        let _ = tx.send(Out::Data(state.kept.clone()));
        match state.exit {
            Some(code) => {
                let _ = tx.send(Out::Exited(code));
            }
            None => state.listeners.push(tx),
        }
        Ok(rx)
    }

    pub fn write(&self, number: u64, data: &str) -> Result<()> {
        let shell = self.live(number)?;
        let mut writer = lock(&shell.writer);
        writer.write_all(data.as_bytes())?;
        writer.flush()?;
        Ok(())
    }

    pub fn resize(&self, number: u64, cols: u16, rows: u16) -> Result<()> {
        lock(&self.live(number)?.master).resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        Ok(())
    }

    pub fn close_all(&self) {
        for shell in lock(&self.0).drain().map(|(_, s)| s) {
            if lock(&shell.state).exit.is_none() {
                let _ = lock(&shell.child).kill();
            }
        }
    }

    fn shell(&self, number: u64) -> Result<Arc<Shell>> {
        match lock(&self.0).get(&number) {
            Some(shell) => Ok(shell.clone()),
            None => bail!("no shell is open for #{number}"),
        }
    }

    fn live(&self, number: u64) -> Result<Arc<Shell>> {
        let shell = self.shell(number)?;
        if lock(&shell.state).exit.is_some() {
            bail!("the shell for #{number} has ended");
        }
        Ok(shell)
    }
}
