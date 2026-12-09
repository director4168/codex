<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

# codex-utils-pty

用于在伪终端（PTY，pseudo terminal）或常规管道（pipes）中启动交互式进程（interactive processes）的轻量级辅助工具。公共应用程序编程接口（API）保持精简，并在两种后端（backends）上提供一致的接口，使调用方可以根据需要切换（例如，启用或禁用终端（TTY））。

## API 接口

- `spawn_pty_process(program, args, cwd, env, arg0, size)` → `SpawnedProcess`
- `spawn_pipe_process(program, args, cwd, env, arg0)` → `SpawnedProcess`
- `spawn_pipe_process_no_stdin(program, args, cwd, env, arg0)` → `SpawnedProcess`
- `combine_output_receivers(stdout_rx, stderr_rx)` → `broadcast::Receiver<Vec<u8>>`
- `conpty_supported()` → `bool`（仅限 Windows；在其他平台上始终为 true）
- `TerminalSize { rows, cols }` 以字符单元（character cells）为单位设置伪终端的尺寸。
- `ProcessHandle` 提供：
  - `writer_sender()` → `mpsc::Sender<Vec<u8>>`（标准输入（stdin））
  - `resize(TerminalSize)`
  - `close_stdin()`
  - `has_exited()`, `exit_code()`, `terminate()`
- `SpawnedProcess` 包含 `session`、`stdout_rx`、`stderr_rx` 和 `exit_rx`（通过一次性通道（oneshot）传递的退出码（exit code））。

## 使用示例

```rust
use std::collections::HashMap;
use std::path::Path;
use codex_utils_pty::combine_output_receivers;
use codex_utils_pty::spawn_pty_process;
use codex_utils_pty::TerminalSize;

# tokio_test::block_on(async {
let env_map: HashMap<String, String> = std::env::vars().collect();
let spawned = spawn_pty_process(
    "bash",
    &["-lc".into(), "echo hello".into()],
    Path::new("."),
    &env_map,
    &None,
    TerminalSize::default(),
).await?;

let writer = spawned.session.writer_sender();
writer.send(b"exit\n".to_vec()).await?;

// Collect output until the process exits.
let mut output_rx = combine_output_receivers(spawned.stdout_rx, spawned.stderr_rx);
let mut collected = Vec::new();
while let Ok(chunk) = output_rx.try_recv() {
    collected.extend_from_slice(&chunk);
}
let exit_code = spawned.exit_rx.await.unwrap_or(-1);
# let _ = (collected, exit_code);
# anyhow::Ok(())
# });
```

替换为 `spawn_pipe_process` 即可启动不使用终端的子进程（subprocess）；其余 API 保持不变。
使用 `spawn_pipe_process_no_stdin` 可强制关闭标准输入（读取标准输入的命令会立即遇到文件结束标志（EOF））。

## 测试

单元测试（unit tests）位于 `src/lib.rs`，覆盖两种后端（伪终端中的 Python 读取—求值—输出循环（REPL），以及基于管道的标准输入往返传输）。运行命令：

```
just test -p codex-utils-pty --no-capture
```