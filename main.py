"""
portable_pty 使用示例
"""

import time
from portable_pty import PtySystem, PtySize, CommandBuilder

def main():
    # 创建 PTY 系统
    pty_system = PtySystem()

    # 创建 PTY 对，指定终端大小
    size = PtySize(rows=24, cols=80)
    pair = pty_system.openpty(size)

    print(f"PTY 大小: {pair.master.get_size()}")

    # 获取读取器和写入器
    reader = pair.master.try_clone_reader()
    writer = pair.master.take_writer()

    # 创建并执行命令
    cmd = CommandBuilder("sh")
    cmd.arg("-c")
    cmd.arg("echo 'Hello from PTY!'; ls -la; exit 0")

    child = pair.slave.spawn_command(cmd)
    print(f"子进程 ID: {child.process_id()}")

    # 持续读取输出直到进程结束（避免 PTY buffer 满导致死锁）
    output_chunks = []
    while True:
        # 检查进程是否结束
        status = child.try_wait()
        
        # 读取当前可用的输出
        chunk = reader.read(4096)
        if chunk:
            output_chunks.append(chunk)
        
        if status is not None:
            # 进程已结束，再读一次确保输出被消费完
            chunk = reader.read(4096)
            if chunk:
                output_chunks.append(chunk)
            break
        
        time.sleep(0.01)  # 短暂等待避免 CPU 空转

    output = b''.join(output_chunks)
    print(f"输出:\n{output.decode('utf-8', errors='replace')}")
    print(f"退出状态: {status}")
    print(f"是否成功: {status.success()}")
    print(f"退出码: {status.exit_code}")


if __name__ == "__main__":
    main()
