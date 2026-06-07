# QuickPass

My first Rust project! It's a stupid simple command-line tool for quickly generating secure, random passwords.

## Installation

### Prerequisites

- [Rust toolchain](https://www.rust-lang.org/tools/install) (1.85+)

### Build

```sh
git clone <repository-url>
cd quickpass
cargo build --release
```

The compiled binary is at `target/release/quickpass`.

### Make it globally available (so `quickpass` works from any terminal)

Choose one of the methods below. After completing one, open a **new terminal**
and `quickpass --length 12` should work.

**Option A — Copy to `/usr/local/bin` (recommended, system-wide)**

```sh
sudo cp target/release/quickpass /usr/local/bin/
```

**Option B — Copy to `~/.local/bin` (no sudo, user-local)**

```sh
mkdir -p ~/.local/bin
cp target/release/quickpass ~/.local/bin/
```

Then add `~/.local/bin` to your `PATH` if it is not already there:

```sh
# Add this line to ~/.bashrc, ~/.zshrc, or ~/.config/fish/config.fish
export PATH="$HOME/.local/bin:$PATH"
```

**Option C — Install via Cargo (build + copy to Cargo's bin dir in one step)**

```sh
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH` (Rust's installer usually handles
this automatically):

```sh
# Add this line to your shell rc file if ~/.cargo/bin is not already in PATH
export PATH="$HOME/.cargo/bin:$PATH"
```

## Usage

### Basic

```
quickpass --length 16
```

When no character-set flags are given, the password contains only **lowercase
letters** by default.

### Getting help

To see all available options and flags directly in the terminal:

```sh
quickpass --help
# or
quickpass -h
```

### Flags

| Flag            | Short | Description                                  |
|-----------------|-------|----------------------------------------------|
| `--length <N>`  | `-l`  | Password length (required)                   |
| `--upper`       | `-U`  | Include uppercase letters (A–Z)              |
| `--lower`       | `-L`  | Include lowercase letters (a–z)              |
| `--numbers`     | `-n`  | Include numeric digits (0–9)                 |
| `--symbols`     | `-s`  | Include symbols (`! @ # $ & *`)              |
| `--help`        | `-h`  | Print help information                       |
| `--version`     | `-V`  | Print version                                |

### Examples

Generate a 16-character lowercase-only password:

```sh
quickpass --length 16
```

Generate a 12-character password with uppercase, numbers, and symbols (no
lowercase):

```sh
quickpass -l 12 --upper --numbers --symbols
```

Generate a 20-character password with uppercase, lowercase, and numbers:

```sh
quickpass -l 20 --upper --lower --numbers
```

Generate a 24-character password that includes all four character sets:

```sh
quickpass --length 24 --upper --lower --numbers --symbols
```

Generate a numeric-only PIN (8 digits):

```sh
quickpass -l 8 --numbers
```

Generate a password with uppercase letters only:

```sh
quickpass -l 20 --upper
```

Generate a password with symbols and numbers (no letters at all):

```sh
quickpass -l 16 --numbers --symbols
```

Generate a password with uppercase and lowercase only:

```sh
quickpass -l 14 --upper --lower
```

### Error handling

If the requested length is smaller than the number of character sets you
enable, QuickPass prints an error:

```sh
$ quickpass -l 2 --upper --numbers --symbols
Error: "Password length (2) is too short to include at least one character from
each of the 3 requested character set(s). Minimum length required: 3."
```

## Development

```sh
cargo build          # debug build
cargo build --release # release build
cargo test           # run tests
cargo clippy         # lint
cargo fmt            # format
```
