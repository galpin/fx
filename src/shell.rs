use anyhow::{Result, bail};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const KEEP: usize = 256 * 1024;

// GitHub numbers start at 1, so 0 never names a change.
pub const PROJECT: u64 = 0;

pub enum Out {
    Data(Vec<u8>),
    Exited(u32),
}

#[derive(Default)]
struct State {
    kept: Vec<u8>,
    // Every byte the shell has printed, so a reconnect can ask for what it missed.
    total: u64,
    listeners: Vec<Sender<Out>>,
    exit: Option<u32>,
}

struct Shell {
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    tty: Option<String>,
    cwd: PathBuf,
    // A dropped change's worktree comes back at the same path as a new directory.
    made: Made,
    state: Mutex<State>,
}

impl Shell {
    fn current(&self) -> bool {
        made(&self.cwd) == Some(self.made)
    }

    // Hangs up every process on the shell's terminal so background jobs do not outlive it. After
    // the shell exits, its jobs have no terminal and keep running, as in any terminal.
    fn end(&self) {
        if lock(&self.state).exit.is_some() {
            return;
        }
        let hung_up = self.tty.as_deref().is_some_and(hang_up);
        if !hung_up {
            let _ = lock(&self.killer).kill();
        }
    }
}

// `ps -t` finds the terminal's processes where macOS's `pkill -t` matches none.
fn hang_up(tty: &str) -> bool {
    let Ok(listed) = std::process::Command::new("ps")
        .args(["-t", tty, "-o", "pid="])
        .output()
    else {
        return false;
    };
    let pids: Vec<_> = String::from_utf8_lossy(&listed.stdout)
        .split_whitespace()
        .map(str::to_string)
        .collect();
    !pids.is_empty()
        && std::process::Command::new("kill")
            .arg("-HUP")
            .args(&pids)
            .status()
            .is_ok_and(|s| s.success())
}

type Made = (u64, Option<SystemTime>);

// The creation time as well as the inode, because some file systems reuse an inode soon after a
// delete.
fn made(path: &Path) -> Option<Made> {
    std::fs::metadata(path)
        .ok()
        .map(|m| (m.ino(), m.created().ok()))
}

#[derive(Default)]
pub struct Shells(Mutex<HashMap<u64, Arc<Shell>>>);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shells {
    pub fn open(&self, number: u64, cwd: &Path) -> Result<()> {
        let mut shells = lock(&self.0);
        if shells.get(&number).is_some_and(|shell| {
            lock(&shell.state).exit.is_none() && shell.current() && shell.cwd == cwd
        }) {
            return Ok(());
        }
        // Off the lock, as hanging up runs ps and kill.
        if let Some(stale) = shells.remove(&number) {
            std::thread::spawn(move || stale.end());
        }
        let Some(made) = made(cwd) else {
            bail!("{} is missing", cwd.display());
        };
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
        let mut child = pair.slave.spawn_command(command)?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        // ps names a terminal without its /dev/: ttys003 on macOS, pts/3 on Linux.
        let tty = pair
            .master
            .tty_name()
            .and_then(|p| Some(p.strip_prefix("/dev").ok()?.to_str()?.to_string()));
        let shell = Arc::new(Shell {
            master: Mutex::new(pair.master),
            writer: Mutex::new(writer),
            killer: Mutex::new(child.clone_killer()),
            tty,
            cwd: cwd.to_path_buf(),
            made,
            state: Mutex::default(),
        });
        shells.insert(number, shell.clone());
        let (read_all, done_reading) = channel::<()>();
        let reading = shell.clone();
        std::thread::spawn(move || {
            let _read_all = read_all;
            let mut buf = [0u8; 4096];
            // The master reports an error rather than EOF once the shell is gone.
            while let Ok(n) = reader.read(&mut buf)
                && n > 0
            {
                let mut state = lock(&reading.state);
                state.total += n as u64;
                state.kept.extend_from_slice(&buf[..n]);
                if state.kept.len() > KEEP {
                    // Cut at a line, so a replay does not start inside an escape sequence.
                    let mut cut = state.kept.len() - KEEP;
                    cut += state.kept[cut..]
                        .iter()
                        .position(|&b| b == b'\n')
                        .map_or(0, |i| i + 1);
                    state.kept.drain(..cut);
                }
                state
                    .listeners
                    .retain(|l| l.send(Out::Data(buf[..n].to_vec())).is_ok());
            }
        });
        std::thread::spawn(move || {
            let code = child.wait().map_or(1, |status| status.exit_code());
            // The last output can trail the exit; a background job may hold the pty open forever.
            let _ = done_reading.recv_timeout(Duration::from_millis(200));
            let mut state = lock(&shell.state);
            state.exit = Some(code);
            for listener in state.listeners.drain(..) {
                let _ = listener.send(Out::Exited(code));
            }
        });
        Ok(())
    }

    // The output from byte `from`, or from the oldest kept byte, and the byte it starts at. For a
    // shell that has ended, the receiver then gets its exit.
    pub fn attach(&self, number: u64, from: u64) -> Result<(u64, Receiver<Out>)> {
        let shell = self.shell(number)?;
        let (tx, rx) = channel();
        let mut state = lock(&shell.state);
        let oldest = state.total - state.kept.len() as u64;
        let start = from.clamp(oldest, state.total);
        let _ = tx.send(Out::Data(state.kept[(start - oldest) as usize..].to_vec()));
        match state.exit {
            Some(code) => {
                let _ = tx.send(Out::Exited(code));
            }
            None => state.listeners.push(tx),
        }
        Ok((start, rx))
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

    pub fn prune(&self) {
        let stale: Vec<_> = lock(&self.0)
            .extract_if(|_, shell| !shell.current())
            .collect();
        for (_, shell) in stale {
            shell.end();
        }
    }

    pub fn close_all(&self) {
        let all: Vec<_> = lock(&self.0).drain().collect();
        for (_, shell) in all {
            shell.end();
        }
    }

    fn shell(&self, number: u64) -> Result<Arc<Shell>> {
        match lock(&self.0).get(&number) {
            Some(shell) => Ok(shell.clone()),
            None if number == PROJECT => bail!("the project shell is not open"),
            None => bail!("no shell is open for #{number}"),
        }
    }

    fn live(&self, number: u64) -> Result<Arc<Shell>> {
        let shell = self.shell(number)?;
        if lock(&shell.state).exit.is_some() {
            if number == PROJECT {
                bail!("the project shell has ended");
            }
            bail!("the shell for #{number} has ended");
        }
        Ok(shell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worktree_made_again_gets_a_new_shell() {
        let dir = std::env::temp_dir().join(format!("fx-shell-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shells = Shells::default();
        shells.open(1, &dir).unwrap();
        let first = shells.shell(1).unwrap();
        shells.open(1, &dir).unwrap();
        assert!(Arc::ptr_eq(&first, &shells.shell(1).unwrap()));

        std::fs::remove_dir(&dir).unwrap();
        std::fs::create_dir(&dir).unwrap();
        shells.prune();
        assert!(shells.shell(1).is_err());
        shells.open(1, &dir).unwrap();
        assert!(!Arc::ptr_eq(&first, &shells.shell(1).unwrap()));
        shells.close_all();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn the_project_shell_is_kept_beside_a_changes() {
        let dir = std::env::temp_dir().join(format!("fx-shell-project-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shells = Shells::default();
        shells.open(PROJECT, &dir).unwrap();
        shells.open(1, &dir).unwrap();
        assert!(!Arc::ptr_eq(
            &shells.shell(PROJECT).unwrap(),
            &shells.shell(1).unwrap()
        ));
        shells.close_all();
        assert!(shells.shell(PROJECT).is_err());
        assert!(shells.shell(1).is_err());
        std::fs::remove_dir(&dir).unwrap();
    }
}
