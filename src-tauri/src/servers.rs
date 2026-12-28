use std::{
    fs::File,
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use windows_sys::Win32::System::{
    Console::{
        AttachConsole, FreeConsole, GenerateConsoleCtrlEvent, SetConsoleCtrlHandler, CTRL_C_EVENT,
    },
    JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    },
};

use crate::{api, phone};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Clone, PartialEq, Default)]
#[serde(tag = "kind", content = "message", rename_all = "lowercase")]
pub enum State {
    #[default]
    Starting,
    Ready,
    Failed(String),
}

#[derive(Default)]
struct Server {
    child: Option<Child>,
    error: Option<String>,
}

impl Server {
    fn launch(&mut self, command: Result<Command, String>, log: &Path) {
        match command.and_then(|command| spawn(command, log)) {
            Ok(child) => self.child = Some(child),
            Err(error) => self.error = Some(error),
        }
    }

    fn state(&mut self, name: &str, healthy: bool) -> State {
        if healthy {
            return State::Ready;
        }
        if let Some(error) = &self.error {
            return State::Failed(error.clone());
        }
        match self.child.as_mut().map(Child::try_wait) {
            Some(Ok(None)) => State::Starting,
            _ => State::Failed(format!("{name} stopped. Its log has the reason.")),
        }
    }

    /// Asks the process to exit cleanly so it can close its database.
    fn stop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        unsafe {
            FreeConsole();
            if AttachConsole(child.id()) != 0 {
                // ignore the Ctrl+C ourselves, it reaches everyone on that console
                SetConsoleCtrlHandler(None, 1);
                GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0);
                wait(&mut child, Duration::from_secs(10));
                FreeConsole();
                SetConsoleCtrlHandler(None, 0);
            }
        }
        if !matches!(child.try_wait(), Ok(Some(_))) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[derive(Default)]
pub struct Servers {
    suwayomi: Server,
    syncyomi: Server,
}

/// How to run Suwayomi for the profile in use.
pub struct Reader<'a> {
    pub program: PathBuf,
    /// Empty means Suwayomi's own default library.
    pub data_dir: &'a str,
    pub port: u16,
    pub share_on_network: bool,
}

impl Servers {
    /// A server that already answers was started by someone else: use it and leave it running.
    pub fn start_sync_server(&mut self, program: &Path, data: &Path, log: &Path) {
        self.syncyomi = Server::default();
        if !sync_server_healthy(data) {
            self.syncyomi.launch(syncyomi(program, data), log);
        }
    }

    pub fn start_reader(&mut self, reader: &Reader, log: &Path) {
        self.suwayomi = Server::default();
        if !reader_healthy(reader.port) {
            self.suwayomi.launch(suwayomi(reader), log);
        }
    }

    pub fn states(&mut self, reader_up: bool, sync_up: bool) -> (State, State) {
        (
            self.suwayomi.state("Suwayomi", reader_up),
            self.syncyomi.state("SyncYomi", sync_up),
        )
    }

    pub fn stop_reader(&mut self) {
        self.suwayomi.stop();
    }

    pub fn stop(&mut self) {
        self.suwayomi.stop();
        self.syncyomi.stop();
    }
}

pub fn reader_healthy(port: u16) -> bool {
    api::graphql(port, "{ __typename }").is_ok()
}

/// The API answers a while before the web pages do.
pub fn pages_ready(port: u16) -> bool {
    api::responds(&format!("http://127.0.0.1:{port}/"))
}

pub fn sync_server_healthy(data: &Path) -> bool {
    let port = phone::sync_listener(data).port;
    api::responds(&format!("http://127.0.0.1:{port}/api/healthz/liveness"))
}

fn suwayomi(reader: &Reader) -> Result<Command, String> {
    let java = reader.program.join(r"jre\bin\java.exe");
    let jar = reader.program.join(r"bin\Suwayomi-Server.jar");
    if !java.is_file() || !jar.is_file() {
        return Err("Suwayomi is not installed. Reopen Kakurega to download it.".into());
    }

    let ip = if reader.share_on_network {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let config = "-Dsuwayomi.tachidesk.config.server";
    let mut command = Command::new(java);
    command
        .current_dir(&reader.program)
        .arg("--add-exports=java.desktop/sun.awt=ALL-UNNAMED")
        .arg(format!("{config}.ip={ip}"))
        .arg(format!("{config}.port={}", reader.port))
        .arg(format!("{config}.initialOpenInBrowserEnabled=false"))
        .arg(format!("{config}.systemTrayEnabled=false"));
    if !reader.data_dir.is_empty() {
        command.arg(format!("{config}.rootDir={}", reader.data_dir));
    }
    command.arg("-jar").arg(jar);
    Ok(command)
}

fn syncyomi(program: &Path, data: &Path) -> Result<Command, String> {
    let exe = program.join("syncyomi.exe");
    if !exe.is_file() {
        return Err("SyncYomi is not installed. Reopen Kakurega to download it.".into());
    }
    let mut command = Command::new(exe);
    command.current_dir(data).arg("--config").arg(data);
    Ok(command)
}

fn spawn(mut command: Command, log: &Path) -> Result<Child, String> {
    let output = File::create(log).map_err(|e| e.to_string())?;
    let errors = output.try_clone().map_err(|e| e.to_string())?;
    // "ignore Ctrl+C" is inherited from whoever launched us and would make stop() fail
    unsafe {
        SetConsoleCtrlHandler(None, 0);
    }
    let child = command
        .stdout(output)
        .stderr(errors)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    unsafe {
        AssignProcessToJobObject(job() as _, child.as_raw_handle() as _);
    }
    Ok(child)
}

/// Windows closes this job when we die, taking the servers with it.
fn job() -> isize {
    static JOB: OnceLock<isize> = OnceLock::new();
    *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            size_of_val(&limits) as u32,
        );
        job as isize
    })
}

fn wait(child: &mut Child, limit: Duration) {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline && matches!(child.try_wait(), Ok(None)) {
        thread::sleep(Duration::from_millis(100));
    }
}
