# Caltrust

A fast, zero-dependency command-line calculator written in Rust.

## Features

- **Zero Dependencies:** Built purely with the Rust standard library (`std`) for instant startup and a small binary footprint.
- **Custom Recursive Descent Parser:** Supports operator precedence (PEMDAS/BODMAS), right-associative exponentiation (`^`), unary signs (`+`/`-`), and parentheses.
- **Clean Output:** Automatically formats whole numbers without trailing `.0`, trims unnecessary decimal zeros, and uses scientific notation for extreme values.
- **Pipeline Ready:** Supports reading expressions directly from standard input (`stdin`).
- **Scientific Notation:** Supports scientific notation in mathematical expressions.

## Installation

### Prebuilt Binary (Linux x86_64)

Download the latest precompiled binary from [GitHub Releases](https://github.com/achmadgayuh/Caltrust/releases).

For version `0.2.0`:

```bash
curl -fL \
  https://github.com/achmadgayuh/Caltrust/releases/download/v0.2.0/caltrust \
  -o caltrust

chmod +x caltrust
sudo install -Dm755 caltrust /usr/local/bin/caltrust
```

Verify the installation:

```bash
caltrust --version
```

### From Source (Cargo)

```bash
git clone https://github.com/achmadgayuh/Caltrust.git
cd Caltrust
cargo install --path .
```

## Usage

```bash
caltrust 15000 + 2500
# 17500

caltrust "(10 + 5) / 2"
# 7.5

caltrust 2 ^ 3 ^ 2
# 512

echo "25000 * 3" | caltrust
# 75000
```

### Shell Tip (Avoid `*` Wildcard Expansion)

In Unix shells like Zsh or Bash, an unquoted `*` surrounded by spaces may be expanded into filenames in the current directory.

To use `*` freely without quotes in **Zsh**, add these aliases to your `~/.zshrc`:

```zsh
alias caltrust='noglob caltrust'
alias ct='noglob caltrust'
```

## License

This project is licensed under the [MIT License](LICENSE).
