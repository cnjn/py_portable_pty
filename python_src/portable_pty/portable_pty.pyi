"""
portable_pty - 跨平台伪终端 (PTY) 库

提供用于操作系统伪终端接口的跨平台 API。

基本用法::

    from portable_pty import PtySystem, PtySize, CommandBuilder

    # 创建 PTY 系统
    pty_system = PtySystem()

    # 创建 PTY 对
    size = PtySize(rows=24, cols=80)
    pair = pty_system.openpty(size)

    # 在 PTY 中运行命令
    cmd = CommandBuilder("bash")
    child = pair.slave.spawn_command(cmd)

    # 获取读取器和写入器
    reader = pair.master.try_clone_reader()
    writer = pair.master.take_writer()

    # 发送命令
    writer.write(b"ls -la\\r\\n")

    # 读取输出
    output = reader.read(4096)
"""

from typing import Optional


class PtySize:
    """
    PTY 终端尺寸

    表示 PTY 可见显示区域的大小
    """

    rows: int
    """文本行数"""
    cols: int
    """文本列数"""
    pixel_width: int
    """单元格像素宽度（部分系统不支持）"""
    pixel_height: int
    """单元格像素高度（部分系统不支持）"""

    def __init__(
        self,
        rows: int = 24,
        cols: int = 80,
        pixel_width: int = 0,
        pixel_height: int = 0,
    ) -> None:
        """
        创建新的 PtySize

        Args:
            rows: 文本行数，默认 24
            cols: 文本列数，默认 80
            pixel_width: 像素宽度，默认 0
            pixel_height: 像素高度，默认 0
        """
        ...

    def __repr__(self) -> str: ...


class CommandBuilder:
    """
    命令构建器

    用于构建要在 PTY 中执行的命令
    """

    def __init__(self, program: str) -> None:
        """
        创建新的命令构建器

        Args:
            program: 要执行的程序路径或名称
        """
        ...

    def arg(self, arg: str) -> None:
        """
        添加单个参数

        Args:
            arg: 要添加的参数
        """
        ...

    def args(self, args: list[str]) -> None:
        """
        添加多个参数

        Args:
            args: 参数列表
        """
        ...

    def env(self, key: str, value: str) -> None:
        """
        设置环境变量

        Args:
            key: 环境变量名
            value: 环境变量值
        """
        ...

    def cwd(self, dir: str) -> None:
        """
        设置工作目录

        Args:
            dir: 工作目录路径
        """
        ...

    @staticmethod
    def new_default_prog() -> "CommandBuilder":
        """
        从默认 shell 创建命令

        Returns:
            CommandBuilder: 使用默认 shell 的命令构建器
        """
        ...

    def __repr__(self) -> str: ...


class ExitStatus:
    """
    进程退出状态

    表示子进程的退出状态
    """

    @property
    def exit_code(self) -> int:
        """获取退出码"""
        ...

    @property
    def signal(self) -> Optional[str]:
        """获取导致退出的信号（如有）"""
        ...

    def success(self) -> bool:
        """检查是否成功退出"""
        ...

    def __repr__(self) -> str: ...
    def __bool__(self) -> bool: ...


class Child:
    """
    PTY 子进程句柄

    用于管理在 PTY 中运行的子进程
    """

    def try_wait(self) -> Optional[ExitStatus]:
        """
        非阻塞检查子进程是否已完成

        Returns:
            Optional[ExitStatus]: 如果进程已完成返回退出状态，否则返回 None
        """
        ...

    def wait(self) -> ExitStatus:
        """
        阻塞等待子进程完成

        Returns:
            ExitStatus: 进程的退出状态
        """
        ...

    def process_id(self) -> Optional[int]:
        """
        获取子进程 ID

        Returns:
            Optional[int]: 进程 ID（如果可用）
        """
        ...

    def kill(self) -> None:
        """终止子进程"""
        ...


class PtyReader:
    """
    PTY 主端读取器

    用于从 PTY 主端读取数据
    """

    def read(self, size: int = 4096) -> bytes:
        """
        读取数据

        Args:
            size: 要读取的最大字节数，默认 4096

        Returns:
            bytes: 读取到的数据
        """
        ...

    def read_all(self) -> bytes:
        """
        读取所有可用数据（非阻塞）

        Returns:
            bytes: 读取到的数据
        """
        ...


class PtyWriter:
    """
    PTY 主端写入器

    用于向 PTY 主端写入数据
    """

    def write(self, data: bytes) -> int:
        """
        写入数据

        Args:
            data: 要写入的数据

        Returns:
            int: 实际写入的字节数
        """
        ...

    def write_all(self, data: bytes) -> None:
        """
        写入全部数据

        Args:
            data: 要写入的数据
        """
        ...

    def flush(self) -> None:
        """刷新写入缓冲区"""
        ...


class MasterPty:
    """
    PTY 主端

    表示 PTY 的控制端，用于读写数据和调整终端大小
    """

    def resize(self, size: PtySize) -> None:
        """
        调整 PTY 窗口大小

        通知内核和子进程窗口大小已更改

        Args:
            size: 新的窗口大小
        """
        ...

    def get_size(self) -> PtySize:
        """
        获取当前 PTY 大小

        Returns:
            PtySize: 当前终端大小
        """
        ...

    def try_clone_reader(self) -> PtyReader:
        """
        获取读取器

        获取用于从 slave 端读取输出的读取器

        Returns:
            PtyReader: PTY 读取器
        """
        ...

    def take_writer(self) -> PtyWriter:
        """
        获取写入器

        获取用于向 slave 端发送数据的写入器
        注意：写入器只能获取一次

        Returns:
            PtyWriter: PTY 写入器
        """
        ...

    def tty_name(self) -> Optional[str]:
        """
        获取 TTY 设备名称（仅 Unix）

        Returns:
            Optional[str]: TTY 设备路径
        """
        ...

    def process_group_leader(self) -> Optional[int]:
        """
        获取进程组领导者 PID（仅 Unix）

        Returns:
            Optional[int]: 进程组领导者的 PID
        """
        ...


class SlavePty:
    """
    PTY 从端

    表示 PTY 的从端，用于在其中生成子进程
    """

    def spawn_command(self, cmd: CommandBuilder) -> Child:
        """
        在 PTY 中执行命令

        Args:
            cmd: 命令构建器

        Returns:
            Child: 子进程句柄
        """
        ...

class PtyPair:
    """
    PTY 对

    包含 master 和 slave 端的 PTY 对
    """

    master: MasterPty
    """PTY 主端"""
    slave: SlavePty
    """PTY 从端"""


class PtySystem:
    """
    PTY 系统

    用于创建 PTY 对的系统接口
    """

    def __init__(self) -> None:
        """创建新的原生 PTY 系统"""
        ...

    def openpty(self, size: PtySize) -> PtyPair:
        """
        打开新的 PTY

        Args:
            size: PTY 窗口大小

        Returns:
            PtyPair: 包含 master 和 slave 的 PTY 对
        """
        ...


def native_pty_system_fn() -> PtySystem:
    """
    获取原生 PTY 系统实例

    Returns:
        PtySystem: 系统原生的 PTY 实现
    """
    ...
