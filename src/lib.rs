use pyo3::exceptions::{PyIOError, PyRuntimeError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize, PtySystem, SlavePty};

/// PTY 终端尺寸
///
/// 表示 PTY 可见显示区域的大小
#[pyclass(name = "PtySize")]
#[derive(Clone)]
pub struct PyPtySize {
    /// 文本行数
    #[pyo3(get, set)]
    pub rows: u16,
    /// 文本列数
    #[pyo3(get, set)]
    pub cols: u16,
    /// 单元格像素宽度（部分系统不支持）
    #[pyo3(get, set)]
    pub pixel_width: u16,
    /// 单元格像素高度（部分系统不支持）
    #[pyo3(get, set)]
    pub pixel_height: u16,
}

#[pymethods]
impl PyPtySize {
    /// 创建新的 PtySize
    ///
    /// Args:
    ///     rows: 文本行数，默认 24
    ///     cols: 文本列数，默认 80
    ///     pixel_width: 像素宽度，默认 0
    ///     pixel_height: 像素高度，默认 0
    #[new]
    #[pyo3(signature = (rows=24, cols=80, pixel_width=0, pixel_height=0))]
    fn new(rows: u16, cols: u16, pixel_width: u16, pixel_height: u16) -> Self {
        PyPtySize {
            rows,
            cols,
            pixel_width,
            pixel_height,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "PtySize(rows={}, cols={}, pixel_width={}, pixel_height={})",
            self.rows, self.cols, self.pixel_width, self.pixel_height
        )
    }
}

impl From<PyPtySize> for PtySize {
    fn from(py_size: PyPtySize) -> Self {
        PtySize {
            rows: py_size.rows,
            cols: py_size.cols,
            pixel_width: py_size.pixel_width,
            pixel_height: py_size.pixel_height,
        }
    }
}

impl From<PtySize> for PyPtySize {
    fn from(size: PtySize) -> Self {
        PyPtySize {
            rows: size.rows,
            cols: size.cols,
            pixel_width: size.pixel_width,
            pixel_height: size.pixel_height,
        }
    }
}

/// 命令构建器
///
/// 用于构建要在 PTY 中执行的命令
#[pyclass(name = "CommandBuilder")]
pub struct PyCommandBuilder {
    inner: CommandBuilder,
}

#[pymethods]
impl PyCommandBuilder {
    /// 创建新的命令构建器
    ///
    /// Args:
    ///     program: 要执行的程序路径或名称
    #[new]
    fn new(program: &str) -> Self {
        PyCommandBuilder {
            inner: CommandBuilder::new(program),
        }
    }

    /// 添加单个参数
    ///
    /// Args:
    ///     arg: 要添加的参数
    fn arg(&mut self, arg: &str) {
        self.inner.arg(arg);
    }

    /// 添加多个参数
    ///
    /// Args:
    ///     args: 参数列表
    fn args(&mut self, args: Vec<String>) {
        self.inner.args(args);
    }

    /// 设置环境变量
    ///
    /// Args:
    ///     key: 环境变量名
    ///     value: 环境变量值
    fn env(&mut self, key: &str, value: &str) {
        self.inner.env(key, value);
    }

    /// 设置工作目录
    ///
    /// Args:
    ///     dir: 工作目录路径
    fn cwd(&mut self, dir: &str) {
        self.inner.cwd(dir);
    }

    /// 从默认 shell 创建命令
    ///
    /// Returns:
    ///     CommandBuilder: 使用默认 shell 的命令构建器
    #[staticmethod]
    fn new_default_prog() -> Self {
        PyCommandBuilder {
            inner: CommandBuilder::new_default_prog(),
        }
    }

    fn __repr__(&self) -> String {
        format!("CommandBuilder({:?})", self.inner)
    }
}

/// 进程退出状态
///
/// 表示子进程的退出状态
#[pyclass(name = "ExitStatus")]
#[derive(Clone)]
pub struct PyExitStatus {
    code: u32,
    signal: Option<String>,
}

#[pymethods]
impl PyExitStatus {
    /// 获取退出码
    #[getter]
    fn exit_code(&self) -> u32 {
        self.code
    }

    /// 获取导致退出的信号（如有）
    #[getter]
    fn signal(&self) -> Option<String> {
        self.signal.clone()
    }

    /// 检查是否成功退出
    fn success(&self) -> bool {
        self.signal.is_none() && self.code == 0
    }

    fn __repr__(&self) -> String {
        if self.success() {
            "ExitStatus(Success)".to_string()
        } else if let Some(ref sig) = self.signal {
            format!("ExitStatus(Terminated by {})", sig)
        } else {
            format!("ExitStatus(Exited with code {})", self.code)
        }
    }

    fn __bool__(&self) -> bool {
        self.success()
    }
}

impl From<portable_pty::ExitStatus> for PyExitStatus {
    fn from(status: portable_pty::ExitStatus) -> Self {
        PyExitStatus {
            code: status.exit_code(),
            signal: status.signal().map(|s| s.to_string()),
        }
    }
}

/// PTY 子进程句柄
///
/// 用于管理在 PTY 中运行的子进程
#[pyclass(name = "Child")]
pub struct PyChild {
    inner: Arc<Mutex<Box<dyn Child + Send + Sync>>>,
}

#[pymethods]
impl PyChild {
    /// 非阻塞检查子进程是否已完成
    ///
    /// Returns:
    ///     Optional[ExitStatus]: 如果进程已完成返回退出状态，否则返回 None
    fn try_wait(&self) -> PyResult<Option<PyExitStatus>> {
        let mut child = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        child
            .try_wait()
            .map(|opt| opt.map(PyExitStatus::from))
            .map_err(|e| PyIOError::new_err(e.to_string()))
    }

    /// 阻塞等待子进程完成
    ///
    /// Returns:
    ///     ExitStatus: 进程的退出状态
    fn wait(&self, py: Python<'_>) -> PyResult<PyExitStatus> {
        let child = Arc::clone(&self.inner);
        let result = py.detach(move || {
            let mut guard = child.lock().map_err(|e| e.to_string())?;
            guard.wait().map(PyExitStatus::from).map_err(|e| e.to_string())
        });
        result.map_err(|e| PyIOError::new_err(e))
    }

    /// 获取子进程 ID
    ///
    /// Returns:
    ///     Optional[int]: 进程 ID（如果可用）
    fn process_id(&self) -> PyResult<Option<u32>> {
        let child = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(child.process_id())
    }

    /// 终止子进程
    fn kill(&self) -> PyResult<()> {
        let mut child = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        child.kill().map_err(|e| PyIOError::new_err(e.to_string()))
    }
}

/// PTY 主端读取器
///
/// 用于从 PTY 主端读取数据
#[pyclass(name = "PtyReader")]
pub struct PyPtyReader {
    inner: Arc<Mutex<Box<dyn Read + Send>>>,
}

#[pymethods]
impl PyPtyReader {
    /// 读取数据
    ///
    /// Args:
    ///     size: 要读取的最大字节数，默认 4096
    ///
    /// Returns:
    ///     bytes: 读取到的数据
    #[pyo3(signature = (size=4096))]
    fn read<'py>(&self, py: Python<'py>, size: usize) -> PyResult<Bound<'py, PyBytes>> {
        let reader = Arc::clone(&self.inner);
        // 释放 GIL 以允许其他 Python 线程运行
        let result = py.detach(move || {
            let mut guard = reader.lock().map_err(|e| e.to_string())?;
            let mut buffer = vec![0u8; size];
            let n = guard.read(&mut buffer).map_err(|e| e.to_string())?;
            buffer.truncate(n);
            Ok::<_, String>(buffer)
        });
        match result {
            Ok(buffer) => Ok(PyBytes::new(py, &buffer)),
            Err(e) => Err(PyIOError::new_err(e)),
        }
    }

    /// 读取所有可用数据（非阻塞）
    ///
    /// Returns:
    ///     bytes: 读取到的数据
    fn read_all<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let reader = Arc::clone(&self.inner);
        // 释放 GIL 以允许其他 Python 线程运行
        let result = py.detach(move || {
            let mut guard = reader.lock().map_err(|e| e.to_string())?;
            let mut buffer = Vec::new();
            let mut temp = [0u8; 4096];
            loop {
                match guard.read(&mut temp) {
                    Ok(0) => break,
                    Ok(n) => buffer.extend_from_slice(&temp[..n]),
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(e) => return Err(e.to_string()),
                }
            }
            Ok::<_, String>(buffer)
        });
        match result {
            Ok(buffer) => Ok(PyBytes::new(py, &buffer)),
            Err(e) => Err(PyIOError::new_err(e)),
        }
    }
}

/// PTY 主端写入器
///
/// 用于向 PTY 主端写入数据
#[pyclass(name = "PtyWriter")]
pub struct PyPtyWriter {
    inner: Arc<Mutex<Box<dyn Write + Send>>>,
}

#[pymethods]
impl PyPtyWriter {
    /// 写入数据
    ///
    /// Args:
    ///     data: 要写入的数据
    ///
    /// Returns:
    ///     int: 实际写入的字节数
    fn write(&self, py: Python<'_>, data: &[u8]) -> PyResult<usize> {
        let writer = Arc::clone(&self.inner);
        let data = data.to_vec();
        let result = py.detach(move || {
            let mut guard = writer.lock().map_err(|e| e.to_string())?;
            guard.write(&data).map_err(|e| e.to_string())
        });
        result.map_err(|e| PyIOError::new_err(e))
    }

    /// 写入全部数据
    ///
    /// Args:
    ///     data: 要写入的数据
    fn write_all(&self, py: Python<'_>, data: &[u8]) -> PyResult<()> {
        let writer = Arc::clone(&self.inner);
        let data = data.to_vec();
        let result = py.detach(move || {
            let mut guard = writer.lock().map_err(|e| e.to_string())?;
            guard.write_all(&data).map_err(|e| e.to_string())
        });
        result.map_err(|e| PyIOError::new_err(e))
    }

    /// 刷新写入缓冲区
    fn flush(&self, py: Python<'_>) -> PyResult<()> {
        let writer = Arc::clone(&self.inner);
        let result = py.detach(move || {
            let mut guard = writer.lock().map_err(|e| e.to_string())?;
            guard.flush().map_err(|e| e.to_string())
        });
        result.map_err(|e| PyIOError::new_err(e))
    }
}

/// PTY 主端
///
/// 表示 PTY 的控制端，用于读写数据和调整终端大小
#[pyclass(name = "MasterPty")]
pub struct PyMasterPty {
    inner: Arc<Mutex<Box<dyn MasterPty + Send>>>,
}

#[pymethods]
impl PyMasterPty {
    /// 调整 PTY 窗口大小
    ///
    /// 通知内核和子进程窗口大小已更改
    ///
    /// Args:
    ///     size: 新的窗口大小
    fn resize(&self, size: &PyPtySize) -> PyResult<()> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        master.resize(size.clone().into()).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    /// 获取当前 PTY 大小
    ///
    /// Returns:
    ///     PtySize: 当前终端大小
    fn get_size(&self) -> PyResult<PyPtySize> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        master.get_size().map(PyPtySize::from).map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }

    /// 获取读取器
    ///
    /// 获取用于从 slave 端读取输出的读取器
    ///
    /// Returns:
    ///     PtyReader: PTY 读取器
    fn try_clone_reader(&self) -> PyResult<PyPtyReader> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        let reader = master.try_clone_reader().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(PyPtyReader {
            inner: Arc::new(Mutex::new(reader)),
        })
    }

    /// 获取写入器
    ///
    /// 获取用于向 slave 端发送数据的写入器
    /// 注意：写入器只能获取一次
    ///
    /// Returns:
    ///     PtyWriter: PTY 写入器
    fn take_writer(&self) -> PyResult<PyPtyWriter> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        let writer = master.take_writer().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(PyPtyWriter {
            inner: Arc::new(Mutex::new(writer)),
        })
    }

    /// 获取 TTY 设备名称（仅 Unix）
    ///
    /// Returns:
    ///     Optional[str]: TTY 设备路径
    #[cfg(unix)]
    fn tty_name(&self) -> PyResult<Option<String>> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(master.tty_name().map(|p| p.to_string_lossy().to_string()))
    }

    /// 获取进程组领导者 PID（仅 Unix）
    ///
    /// Returns:
    ///     Optional[int]: 进程组领导者的 PID
    #[cfg(unix)]
    fn process_group_leader(&self) -> PyResult<Option<i32>> {
        let master = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(master.process_group_leader())
    }
}

/// PTY 从端
///
/// 表示 PTY 的从端，用于在其中生成子进程
#[pyclass(name = "SlavePty")]
pub struct PySlavePty {
    inner: Arc<Mutex<Option<Box<dyn SlavePty + Send>>>>,
}

#[pymethods]
impl PySlavePty {
    /// 在 PTY 中执行命令
    ///
    /// 注意：调用此方法后，slave 端会被自动关闭
    ///
    /// Args:
    ///     cmd: 命令构建器
    ///
    /// Returns:
    ///     Child: 子进程句柄
    fn spawn_command(&self, cmd: &mut PyCommandBuilder) -> PyResult<PyChild> {
        let mut slave_guard = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        // take() 释放 slave - 这是必要的！
        let slave = slave_guard.take().ok_or_else(|| PyRuntimeError::new_err("SlavePty already used"))?;
        let cmd_inner = std::mem::replace(&mut cmd.inner, CommandBuilder::new(""));
        let child = slave.spawn_command(cmd_inner).map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        // slave 在这里被 drop
        Ok(PyChild {
            inner: Arc::new(Mutex::new(child)),
        })
    }
}

/// PTY 对
///
/// 包含 master 和 slave 端的 PTY 对
#[pyclass(name = "PtyPair")]
pub struct PyPtyPair {
    /// PTY 主端
    #[pyo3(get)]
    pub master: Py<PyMasterPty>,
    /// PTY 从端
    #[pyo3(get)]
    pub slave: Py<PySlavePty>,
}

/// PTY 系统
///
/// 用于创建 PTY 对的系统接口
#[pyclass(name = "PtySystem")]
pub struct PyPtySystem {
    inner: Arc<Mutex<Box<dyn PtySystem + Send>>>,
}

#[pymethods]
impl PyPtySystem {
    /// 创建新的原生 PTY 系统
    #[new]
    fn new() -> Self {
        PyPtySystem {
            inner: Arc::new(Mutex::new(native_pty_system())),
        }
    }

    /// 打开新的 PTY
    ///
    /// Args:
    ///     size: PTY 窗口大小
    ///
    /// Returns:
    ///     PtyPair: 包含 master 和 slave 的 PTY 对
    fn openpty(&self, py: Python<'_>, size: &PyPtySize) -> PyResult<PyPtyPair> {
        let pty_system = self.inner.lock().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        let pair = pty_system.openpty(size.clone().into()).map_err(|e| PyRuntimeError::new_err(e.to_string()))?;

        let master = PyMasterPty {
            inner: Arc::new(Mutex::new(pair.master)),
        };
        let slave = PySlavePty {
            inner: Arc::new(Mutex::new(Some(pair.slave))),
        };

        Ok(PyPtyPair {
            master: Py::new(py, master)?,
            slave: Py::new(py, slave)?,
        })
    }
}

/// 获取原生 PTY 系统实例
///
/// Returns:
///     PtySystem: 系统原生的 PTY 实现
#[pyfunction]
fn native_pty_system_fn() -> PyPtySystem {
    PyPtySystem {
        inner: Arc::new(Mutex::new(native_pty_system())),
    }
}

/// Python 模块
#[pymodule]
#[pyo3(name = "portable_pty")]
fn py_portable_pty(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyPtySize>()?;
    m.add_class::<PyCommandBuilder>()?;
    m.add_class::<PyExitStatus>()?;
    m.add_class::<PyChild>()?;
    m.add_class::<PyPtyReader>()?;
    m.add_class::<PyPtyWriter>()?;
    m.add_class::<PyMasterPty>()?;
    m.add_class::<PySlavePty>()?;
    m.add_class::<PyPtyPair>()?;
    m.add_class::<PyPtySystem>()?;
    m.add_function(wrap_pyfunction!(native_pty_system_fn, m)?)?;
    Ok(())
}
