# rmexten

**A fast, lightweight Rust CLI tool for batch-deleting files by extension.**

`rmexten` is a command-line utility designed to identify and remove files with a specific extension from a target directory. It is particularly useful when working with directories containing large numbers of mixed file types.

Built with Rust, `rmexten` provides multiple file-processing approaches, including multithreaded execution, to make bulk file cleanup straightforward.

## Features

- **Extension-based filtering:** Target files by their extension.
- **Batch deletion:** Remove multiple matching files in a single operation.
- **Directory scanning:** Process files within a specified directory.
- **Multithreaded processing:** Supports parallel file processing.
- **Lightweight:** Built with Rust for efficient execution.

## Installation

### Option 1: Install from crates.io

If you have Rust and Cargo installed:

```bash
cargo install rmexten
```

### Option 2: Install directly from GitHub

```bash
cargo install --git https://github.com/userahmedosman/rmexten
```

### Option 3: Build from source

Clone the repository:

```bash
git clone https://github.com/userahmedosman/rmexten.git
cd rmexten
```

Build and run:

```bash
cargo build --release
```

## Usage

The general command syntax is:

```bash
rmexten <extension> <directory> <action>
```

| Argument | Description |
|---|---|
| `extension` | File extension to search for, such as `txt`, `pdf`, or `log`. |
| `directory` | Target directory to scan. |
| `action` | Operation to perform. Use `-d` or `--delete` to delete matching files. |

### Examples

**Delete all `.txt` files in the current directory:**

```bash
rmexten txt ./ --delete
```

Alternatively, use the short option:

```bash
rmexten txt ./ -d
```

**Delete all `.pdf` files in a specific directory:**

```bash
rmexten pdf /path/to/directory -d
```

Once installed, `rmexten` can be executed from any terminal location.

## Development

Contributions, suggestions, and improvements are welcome.

To explore the source code or contribute:

```bash
git clone https://github.com/userahmedosman/rmexten.git
cd rmexten
```

Run the project locally:

```bash
cargo run -- txt ./ -d
```

Run the test suite:

```bash
cargo test
```

## Safety Notice

<escape>⚠️</escape> **Use with caution.**

`rmexten` performs file deletion, which may result in permanent and irreversible data loss.

- Always verify the target directory before executing a deletion command.
- Double-check the file extension you provide.
- Avoid running the application against system directories or directories containing important data.
- Back up important files before performing bulk deletion.

**The developer is not responsible for data loss resulting from improper use of this utility.**

## Author

**Ahmed Osman**

- GitHub: [@userahmedosman](https://github.com/userahmedosman)
- Portfolio: [new-porto-opal.vercel.app](https://new-porto-opal.vercel.app/)

---

*Built with Rust.*