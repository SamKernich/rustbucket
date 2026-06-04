# 🪣 RustBucket

![Rust](https://img.shields.io/badge/language-Rust-orange?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Windows-blue?style=flat-square&logo=windows)
![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)
![Status](https://img.shields.io/badge/status-In%20Development-yellow?style=flat-square)

RustBucket is a custom shell written in Rust with basic functionality and compatibility with Windows. It is designed as a learning project to explore creating processes, interacting with the OS, parsing user input, and implementing general shell functionality from scratch.

---

## 📋 Prerequisites

- **Rust & Cargo** — install from [rustup.rs](https://rustup.rs) if not already installed
- **Windows 10 or later** — required for ANSI colour/escape sequence support in the terminal
- No other dependencies needed — all crates are downloaded automatically by Cargo on first build

---

## How to Run

```bash
git clone https://github.com/SamKernich/rustbucket.git
cd rustbucket
cargo run
```

For an optimised release build:

```bash
cargo build --release
.\target\release\rustbucket.exe
```

---

## Built-in Commands

| Command | Description | Flags |
|---------|-------------|-------|
| `cd` | Change the current working directory | none |
| `ls` | List files and directories in the current directory | `-l` `-a` `-h` `-R` `-d` `-S` `-t` `-X` |
| `pwd` | Print the current working directory | none |
| `echo` | Print text to the terminal, supports shell variables | `-n` `-e` |
| `cat` | Display a file or concatenate files from stdin | `-n` `-b` `-s` |
| `grep` | Find a string pattern in a file or piped input | `-i` `-v` `-c` `-w` `-n` `-l` |
| `sysinfo` | Display local machine statistics (CPU, memory, disk, network, temps) | `-c` `-m` `-d` `-n` `-s` `-t` |
| `weather` | Fetch and display weather for a given location via `wttr.in` | none |
| `clear` | Clear the terminal screen | none |
| `help` | Display available commands | none |
| `exit` | Exit the shell | none |

---

## External Commands

RustBucket falls back to the host OS for any command not recognised as a builtin. Most standard Windows shell commands (`git`, `cargo`, `python`, `curl`, etc.) work as expected.

---

## Advanced Features

### Piping

Chain commands together with `|`. Output from one command is passed as stdin to the next.

```bash
ls | grep rs
ls | grep rs > out.txt
cat file.txt | grep error
```

### Redirects

Redirect output to a file with `>` (overwrite) or `>>` (append).

```bash
ls > files.txt
echo "hello" >> log.txt
ls | grep rs > filtered.txt
```

### Shell Variables

Assign and use variables within the shell session.

```bash
NAME=Sam
echo $NAME           # Sam
echo $HOME           # C:\Users\Username
echo $PATH           # current PATH value
echo $?              # exit code of last command
```

> **Note:** Variables are local to the shell session. Use `export` (coming soon) to promote them to OS environment variables.

---

## Dependencies

| Crate | Purpose |
|-------|---------|
| [`sysinfo`](https://crates.io/crates/sysinfo) | CPU, memory, disk, network and temperature statistics |
| [`tabled`](https://crates.io/crates/tabled) | Formatted table output for `ls` |
| [`which`](https://crates.io/crates/which) | Locate executables on `$PATH` |
| [`winapi`](https://crates.io/crates/winapi) | Windows API bindings |

---

## Known Limitations

- **Windows only** — Unix-style paths (e.g. `/var/log`) are not supported
- **No `Ctrl+C` handling** — pressing `Ctrl+C` exits the shell rather than cancelling the current input
- **No tab completion** — commands and file paths must be typed in full
- **No scripting support** — `if/else`, loops and `&&`/`||` operators are not yet implemented
- **No command history persistence** — history is not saved between sessions

---

## Next Steps

- [ ] `alias` — define command shortcuts persistent within the session
- [ ] `export` — promote shell variables to real OS environment variables
- [ ] `Ctrl+C` handling — cancel current input without exiting the shell
- [ ] Command history — persist history to `~/.rustbucket_history` and navigate with arrow keys
- [ ] Tab completion — complete commands and file paths
- [ ] Scripting support — `if/else`, `for` loops, `&&` and `||` operators
- [ ] Glob expansion — `*.rs` expands to matching filenames before dispatch
- [ ] Robust error handling — replace panicking `.unwrap()` calls with proper propagation

---

## License

MIT — see [`LICENSE`](LICENSE) for details.
