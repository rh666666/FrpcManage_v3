use crate::config;
use crate::settings;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

#[cfg(windows)]
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use windows_sys::Win32::Foundation::HANDLE;
#[cfg(windows)]
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

/// Windows 启动约束：不弹出控制台窗口。
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const LOG_LIMIT: usize = 2000;
const ROSTER_FILE: &str = "instances.json";
const EVENT_CHANGED: &str = "instance-changed";
const EVENT_LOG: &str = "instance-log";

static ID_SEQ: AtomicU64 = AtomicU64::new(0);

/// 进程作业：应用进程退出（包括崩溃后被系统回收）时，由系统结束作业里的全部 frpc。
#[cfg(windows)]
struct JobObject(OwnedHandle);

#[cfg(windows)]
impl JobObject {
    fn new() -> Result<Self, String> {
        // SAFETY: 传空属性与空名称，创建未命名作业；返回的句柄交给 OwnedHandle 管理。
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(format!(
                "创建进程作业失败：{}",
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: raw 是上面刚创建且尚未被接管的有效句柄。
        let handle = unsafe { OwnedHandle::from_raw_handle(raw as RawHandle) };

        // SAFETY: 全零的 JOBOBJECT_EXTENDED_LIMIT_INFORMATION 是合法初始值，下面只改 LimitFlags。
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: handle 有效，info 的类型和长度与 info class 匹配。
        let ok = unsafe {
            SetInformationJobObject(
                handle.as_raw_handle() as HANDLE,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const std::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            return Err(format!(
                "设置进程作业失败：{}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(Self(handle))
    }

    fn assign(&self, child: &Child) -> Result<(), String> {
        // SAFETY: 作业句柄与子进程句柄在调用期间都有效。
        let ok = unsafe {
            AssignProcessToJobObject(
                self.0.as_raw_handle() as HANDLE,
                child.as_raw_handle() as HANDLE,
            )
        };
        if ok == 0 {
            return Err(format!(
                "将 frpc 加入进程作业失败：{}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }
}

/// 运行实例对外快照。pid / startedAt 为空时不序列化。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrpcInstance {
    pub id: String,
    pub name: String,
    pub config_name: String,
    pub status: InstanceStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InstanceStatus {
    Running,
    Stopped,
    Error,
}

/// `instance-log` 事件载荷。
#[derive(Clone, Serialize)]
pub struct InstanceLog {
    pub id: String,
    pub line: String,
}

/// 花名册条目：仅 id / name / configName 落盘。
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RosterEntry {
    id: String,
    name: String,
    config_name: String,
}

struct ManagedInstance {
    id: String,
    name: String,
    config_name: String,
    status: InstanceStatus,
    pid: Option<u32>,
    started_at: Option<u64>,
    child: Option<Child>,
    logs: VecDeque<String>,
}

impl ManagedInstance {
    fn from_roster(entry: RosterEntry) -> Self {
        Self {
            id: entry.id,
            name: entry.name,
            config_name: entry.config_name,
            status: InstanceStatus::Stopped,
            pid: None,
            started_at: None,
            child: None,
            logs: VecDeque::new(),
        }
    }

    fn snapshot(&self) -> FrpcInstance {
        FrpcInstance {
            id: self.id.clone(),
            name: self.name.clone(),
            config_name: self.config_name.clone(),
            status: self.status,
            pid: self.pid,
            started_at: self.started_at,
        }
    }
}

struct Inner {
    order: Vec<String>,
    by_id: HashMap<String, ManagedInstance>,
}

impl Inner {
    fn snapshots(&self) -> Vec<FrpcInstance> {
        self.order
            .iter()
            .filter_map(|id| self.by_id.get(id).map(ManagedInstance::snapshot))
            .collect()
    }

    fn roster(&self) -> Vec<RosterEntry> {
        self.order
            .iter()
            .filter_map(|id| {
                self.by_id.get(id).map(|inst| RosterEntry {
                    id: inst.id.clone(),
                    name: inst.name.clone(),
                    config_name: inst.config_name.clone(),
                })
            })
            .collect()
    }

    /// 已占用该配置的实例。配置名在 Windows 上按大小写不敏感比较。
    fn instance_for_config(&self, config_name: &str) -> Option<&ManagedInstance> {
        self.order
            .iter()
            .filter_map(|id| self.by_id.get(id))
            .find(|inst| same_config(&inst.config_name, config_name))
    }

    /// 正在运行同一配置的其它实例（排除 `id` 自己）。
    fn running_conflict(&self, id: &str, config_name: &str) -> Option<&ManagedInstance> {
        self.order
            .iter()
            .filter_map(|other_id| self.by_id.get(other_id))
            .find(|other| {
                other.id != id
                    && other.child.is_some()
                    && same_config(&other.config_name, config_name)
            })
    }
}

/// 实例运行时状态：花名册 + 子进程 + 日志环。日志与 PID 不落盘。
pub struct ProcessManager {
    inner: Mutex<Inner>,
    /// 所有 frpc 都加入同一个作业；作业句柄关闭时系统会一并结束它们。
    #[cfg(windows)]
    job: Result<JobObject, String>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn new_id() -> String {
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{}-{seq}", now_ms())
}

/// 配置名是否指向同一份配置。Windows 文件系统默认不区分大小写。
fn same_config(a: &str, b: &str) -> bool {
    #[cfg(windows)]
    {
        a.to_lowercase() == b.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

fn roster_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join(ROSTER_FILE))
}

fn emit_changed(app: &AppHandle, list: &[FrpcInstance]) {
    let _ = app.emit(EVENT_CHANGED, list);
}

fn persist(app: &AppHandle, inner: &Inner) -> Result<(), String> {
    let path = roster_path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let raw = serde_json::to_string_pretty(&inner.roster()).map_err(|e| e.to_string())?;
    fs::write(&path, raw).map_err(|e| format!("保存实例列表失败：{e}"))
}

fn spawn_frpc(frpc_path: &PathBuf, config_path: &PathBuf) -> Result<Child, String> {
    let mut cmd = Command::new(frpc_path);
    cmd.arg("-c")
        .arg(config_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map_err(|e| format!("启动 frpc 失败：{e}"))
}

/// 丢弃一个刚启动但未通过状态检查的子进程。
fn discard_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn spawn_pipe_reader(app: AppHandle, id: String, pipe: impl Read + Send + 'static) {
    thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut raw = Vec::new();
        loop {
            raw.clear();
            match reader.read_until(b'\n', &mut raw) {
                Ok(0) => break,
                Ok(_) => {
                    if raw.ends_with(&[b'\n']) {
                        raw.pop();
                    }
                    if raw.ends_with(&[b'\r']) {
                        raw.pop();
                    }
                    let line = String::from_utf8_lossy(&raw).into_owned();
                    let mgr = app.state::<ProcessManager>();
                    if mgr.push_log(&id, &line) {
                        let _ = app.emit(
                            EVENT_LOG,
                            InstanceLog {
                                id: id.clone(),
                                line,
                            },
                        );
                    }
                }
                Err(_) => break,
            }
        }
    });
}

fn spawn_waiter(app: AppHandle, id: String) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(80));
        let mgr = app.state::<ProcessManager>();
        let outcome = {
            let mut inner = match mgr.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            let Some(inst) = inner.by_id.get_mut(&id) else {
                return;
            };
            let Some(child) = inst.child.as_mut() else {
                return;
            };
            match child.try_wait() {
                Ok(None) => None,
                Ok(Some(status)) => {
                    inst.child = None;
                    inst.pid = None;
                    inst.started_at = None;
                    inst.status = if status.success() {
                        InstanceStatus::Stopped
                    } else {
                        InstanceStatus::Error
                    };
                    Some(inner.snapshots())
                }
                Err(_) => {
                    inst.child = None;
                    inst.pid = None;
                    inst.started_at = None;
                    inst.status = InstanceStatus::Error;
                    Some(inner.snapshots())
                }
            }
        };
        if let Some(list) = outcome {
            emit_changed(&app, &list);
            return;
        }
    });
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                order: Vec::new(),
                by_id: HashMap::new(),
            }),
            #[cfg(windows)]
            job: JobObject::new(),
        }
    }

    fn lock(&self) -> Result<MutexGuard<'_, Inner>, String> {
        self.inner
            .lock()
            .map_err(|_| "内部状态锁已损坏".to_string())
    }

    /// 从花名册加载；启动后全部为 stopped。
    pub fn hydrate(&self, app: &AppHandle) -> Result<(), String> {
        let path = roster_path(app)?;
        if !path.exists() {
            return Ok(());
        }
        let raw = fs::read_to_string(&path).map_err(|e| format!("读取实例列表失败：{e}"))?;
        let entries: Vec<RosterEntry> =
            serde_json::from_str(&raw).map_err(|e| format!("实例列表解析失败：{e}"))?;
        let mut inner = self.lock()?;
        inner.order.clear();
        inner.by_id.clear();
        for entry in entries {
            if entry.id.is_empty() || inner.by_id.contains_key(&entry.id) {
                continue;
            }
            inner.order.push(entry.id.clone());
            inner
                .by_id
                .insert(entry.id.clone(), ManagedInstance::from_roster(entry));
        }
        Ok(())
    }

    fn list(&self) -> Result<Vec<FrpcInstance>, String> {
        Ok(self.lock()?.snapshots())
    }

    fn push_log(&self, id: &str, line: &str) -> bool {
        let Ok(mut inner) = self.inner.lock() else {
            return false;
        };
        let Some(inst) = inner.by_id.get_mut(id) else {
            return false;
        };
        if inst.logs.len() >= LOG_LIMIT {
            inst.logs.pop_front();
        }
        inst.logs.push_back(line.to_string());
        true
    }

    fn create(
        &self,
        app: &AppHandle,
        name: String,
        config_name: String,
    ) -> Result<FrpcInstance, String> {
        let config_name = config_name.trim().to_string();
        let path = config::config_file_path(app, &config_name)?;
        if !path.is_file() {
            return Err("配置文件不存在".to_string());
        }
        let name = {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                config_name.clone()
            } else {
                trimmed.to_string()
            }
        };
        let mut inner = self.lock()?;
        if let Some(existing) = inner.instance_for_config(&config_name) {
            return Err(format!("该配置已有实例「{}」", existing.name));
        }
        let mut id = new_id();
        while inner.by_id.contains_key(&id) {
            id = new_id();
        }
        let inst = ManagedInstance {
            id: id.clone(),
            name,
            config_name,
            status: InstanceStatus::Stopped,
            pid: None,
            started_at: None,
            child: None,
            logs: VecDeque::new(),
        };
        let snap = inst.snapshot();
        inner.order.push(id.clone());
        inner.by_id.insert(id, inst);
        persist(app, &inner)?;
        let list = inner.snapshots();
        drop(inner);
        emit_changed(app, &list);
        Ok(snap)
    }

    /// 若仍在跑则先停再删。
    fn remove(&self, app: &AppHandle, id: &str) -> Result<(), String> {
        {
            let inner = self.lock()?;
            if !inner.by_id.contains_key(id) {
                return Err("实例不存在".to_string());
            }
        }
        self.reap_child(id)?;
        let mut inner = self.lock()?;
        inner.by_id.remove(id);
        inner.order.retain(|x| x != id);
        persist(app, &inner)?;
        let list = inner.snapshots();
        drop(inner);
        emit_changed(app, &list);
        Ok(())
    }

    fn start(&self, app: &AppHandle, id: &str) -> Result<FrpcInstance, String> {
        let config_name = {
            let inner = self.lock()?;
            let inst = inner
                .by_id
                .get(id)
                .ok_or_else(|| "实例不存在".to_string())?;
            if inst.child.is_some() {
                return Err("实例已在运行".to_string());
            }
            if let Some(other) = inner.running_conflict(id, &inst.config_name) {
                return Err(format!("该配置已有运行中的实例「{}」", other.name));
            }
            inst.config_name.clone()
        };

        let settings = settings::read_settings(app)?;
        let frpc = settings
            .frpc_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "尚未设置 frpc 路径".to_string())?;
        let frpc_path = PathBuf::from(frpc);
        if !frpc_path.is_file() {
            return Err(format!("路径不存在：{frpc}"));
        }
        let config_path = config::config_file_path(app, &config_name)?;
        if !config_path.is_file() {
            return Err("配置文件不存在".to_string());
        }

        let mut child = spawn_frpc(&frpc_path, &config_path)?;

        #[cfg(windows)]
        {
            let job = self
                .job
                .as_ref()
                .map_err(|e| format!("进程作业初始化失败，无法启动 frpc：{e}"))?;
            if let Err(e) = job.assign(&child) {
                discard_child(&mut child);
                return Err(e);
            }
        }

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let pid = child.id();

        let snap = {
            let mut inner = match self.lock() {
                Ok(g) => g,
                Err(e) => {
                    discard_child(&mut child);
                    return Err(e);
                }
            };
            let Some(inst) = inner.by_id.get_mut(id) else {
                discard_child(&mut child);
                return Err("实例不存在".to_string());
            };
            if inst.child.is_some() {
                discard_child(&mut child);
                return Err("实例已在运行".to_string());
            }
            let config_name = inst.config_name.clone();
            if let Some(other) = inner.running_conflict(id, &config_name) {
                let other = other.name.clone();
                discard_child(&mut child);
                return Err(format!("该配置已有运行中的实例「{other}」"));
            }
            let inst = inner.by_id.get_mut(id).expect("实例已在上方确认存在");
            inst.child = Some(child);
            inst.status = InstanceStatus::Running;
            inst.pid = Some(pid);
            inst.started_at = Some(now_ms());
            let snap = inst.snapshot();
            let list = inner.snapshots();
            drop(inner);
            emit_changed(app, &list);
            snap
        };

        if let Some(out) = stdout {
            spawn_pipe_reader(app.clone(), id.to_string(), out);
        }
        if let Some(err) = stderr {
            spawn_pipe_reader(app.clone(), id.to_string(), err);
        }
        spawn_waiter(app.clone(), id.to_string());
        Ok(snap)
    }

    fn reap_child(&self, id: &str) -> Result<FrpcInstance, String> {
        let child_taken = {
            let mut inner = self.lock()?;
            let inst = inner
                .by_id
                .get_mut(id)
                .ok_or_else(|| "实例不存在".to_string())?;
            inst.child.take()
        };
        if let Some(mut child) = child_taken {
            let _ = child.kill();
            let _ = child.wait();
            let mut inner = self.lock()?;
            let inst = inner
                .by_id
                .get_mut(id)
                .ok_or_else(|| "实例不存在".to_string())?;
            inst.status = InstanceStatus::Stopped;
            inst.pid = None;
            inst.started_at = None;
            Ok(inst.snapshot())
        } else {
            let inner = self.lock()?;
            let inst = inner
                .by_id
                .get(id)
                .ok_or_else(|| "实例不存在".to_string())?;
            Ok(inst.snapshot())
        }
    }

    fn stop(&self, app: &AppHandle, id: &str) -> Result<FrpcInstance, String> {
        let before_running = {
            let inner = self.lock()?;
            let inst = inner
                .by_id
                .get(id)
                .ok_or_else(|| "实例不存在".to_string())?;
            inst.child.is_some()
        };
        let snap = self.reap_child(id)?;
        if before_running {
            emit_changed(app, &self.list()?);
        }
        Ok(snap)
    }

    fn restart(&self, app: &AppHandle, id: &str) -> Result<FrpcInstance, String> {
        self.stop(app, id)?;
        self.start(app, id)
    }

    fn stop_all(&self, app: &AppHandle) -> Result<Vec<FrpcInstance>, String> {
        let ids: Vec<String> = {
            let inner = self.lock()?;
            inner
                .order
                .iter()
                .filter(|id| {
                    inner
                        .by_id
                        .get(*id)
                        .map(|inst| inst.child.is_some())
                        .unwrap_or(false)
                })
                .cloned()
                .collect()
        };
        for id in &ids {
            let _ = self.reap_child(id);
        }
        let list = self.list()?;
        if !ids.is_empty() {
            emit_changed(app, &list);
        }
        Ok(list)
    }

    fn logs(&self, id: &str) -> Result<Vec<String>, String> {
        let inner = self.lock()?;
        let inst = inner
            .by_id
            .get(id)
            .ok_or_else(|| "实例不存在".to_string())?;
        Ok(inst.logs.iter().cloned().collect())
    }

    fn clear_logs(&self, id: &str) -> Result<(), String> {
        let mut inner = self.lock()?;
        let inst = inner
            .by_id
            .get_mut(id)
            .ok_or_else(|| "实例不存在".to_string())?;
        inst.logs.clear();
        Ok(())
    }

    /// 同步杀掉全部仍在跑的 frpc。退出路径使用，不发事件。
    pub fn kill_all(&self) {
        let mut inner = match self.inner.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        for inst in inner.by_id.values_mut() {
            if let Some(mut child) = inst.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            inst.status = InstanceStatus::Stopped;
            inst.pid = None;
            inst.started_at = None;
        }
    }
}

#[tauri::command]
pub fn list_instances(manager: State<ProcessManager>) -> Result<Vec<FrpcInstance>, String> {
    manager.list()
}

#[tauri::command]
pub fn create_instance(
    app: AppHandle,
    manager: State<ProcessManager>,
    name: String,
    config_name: String,
) -> Result<FrpcInstance, String> {
    manager.create(&app, name, config_name)
}

#[tauri::command]
pub fn remove_instance(
    app: AppHandle,
    manager: State<ProcessManager>,
    id: String,
) -> Result<(), String> {
    manager.remove(&app, &id)
}

#[tauri::command]
pub fn start_instance(
    app: AppHandle,
    manager: State<ProcessManager>,
    id: String,
) -> Result<FrpcInstance, String> {
    manager.start(&app, &id)
}

#[tauri::command]
pub fn stop_instance(
    app: AppHandle,
    manager: State<ProcessManager>,
    id: String,
) -> Result<FrpcInstance, String> {
    manager.stop(&app, &id)
}

#[tauri::command]
pub fn restart_instance(
    app: AppHandle,
    manager: State<ProcessManager>,
    id: String,
) -> Result<FrpcInstance, String> {
    manager.restart(&app, &id)
}

#[tauri::command]
pub fn stop_all_instances(
    app: AppHandle,
    manager: State<ProcessManager>,
) -> Result<Vec<FrpcInstance>, String> {
    manager.stop_all(&app)
}

#[tauri::command]
pub fn get_instance_logs(
    manager: State<ProcessManager>,
    id: String,
) -> Result<Vec<String>, String> {
    manager.logs(&id)
}

#[tauri::command]
pub fn clear_instance_logs(manager: State<ProcessManager>, id: String) -> Result<(), String> {
    manager.clear_logs(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instance(id: &str, name: &str, config_name: &str, running: bool) -> ManagedInstance {
        let child = if running {
            Some(
                Command::new("cmd")
                    .args(["/C", "exit", "0"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("启动测试子进程失败"),
            )
        } else {
            None
        };
        ManagedInstance {
            id: id.to_string(),
            name: name.to_string(),
            config_name: config_name.to_string(),
            status: if running {
                InstanceStatus::Running
            } else {
                InstanceStatus::Stopped
            },
            pid: child.as_ref().map(Child::id),
            started_at: None,
            child,
            logs: VecDeque::new(),
        }
    }

    fn cleanup(inner: &mut Inner) {
        for inst in inner.by_id.values_mut() {
            if let Some(mut child) = inst.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    #[test]
    fn config_names_follow_platform_case_rules() {
        assert!(same_config("demo", "demo"));
        assert!(!same_config("demo", "demo2"));
        assert_eq!(same_config("Demo", "demo"), cfg!(windows));
    }

    #[test]
    fn running_conflict_only_finds_other_running_instance_with_same_config() {
        let mut inner = Inner {
            order: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            by_id: HashMap::new(),
        };
        inner
            .by_id
            .insert("a".into(), instance("a", "甲", "demo", true));
        inner
            .by_id
            .insert("b".into(), instance("b", "乙", "demo", false));
        inner
            .by_id
            .insert("c".into(), instance("c", "丙", "other", true));
        inner
            .by_id
            .insert("d".into(), instance("d", "丁", "demo", false));

        assert!(inner.running_conflict("a", "demo").is_none());
        assert_eq!(
            inner.running_conflict("b", "demo").map(|i| i.name.as_str()),
            Some("甲")
        );
        assert_eq!(
            inner
                .running_conflict("b", "other")
                .map(|i| i.name.as_str()),
            Some("丙")
        );
        assert!(inner.running_conflict("b", "unused").is_none());
        assert_eq!(
            inner.instance_for_config("demo").map(|i| i.name.as_str()),
            Some("甲")
        );

        cleanup(&mut inner);
    }

    #[cfg(windows)]
    #[test]
    fn dropping_job_terminates_assigned_child() {
        use std::time::Instant;

        let job = JobObject::new().expect("创建进程作业失败");
        let mut child = Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 ping 失败");
        job.assign(&child).expect("加入进程作业失败");
        drop(job);

        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match child.try_wait().expect("查询子进程状态失败") {
                Some(_) => break,
                None if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
                None => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("作业句柄关闭后子进程仍在运行");
                }
            }
        }
    }
}
