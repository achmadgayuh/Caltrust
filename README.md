# Caltrust

A fast, zero-dependency command-line calculator written in Rust.

## Features
- **Zero Dependencies:** Built purely with the Rust standard library (`std`) for instant startup and tiny binary size.
- **Custom Recursive Descent Parser:** Full support for operator precedence (PEMDAS/BODMAS), right-associative exponentiation (`^`), unary signs (`+`/`-`), and parentheses.
- **Clean Output:** Automatically formats whole numbers without trailing `.0` and trims unnecessary decimal zeros.

## Installation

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
```

### Shell Tip (Avoid `*` Wildcard Expansion)
In Unix shells like Zsh or Bash, an unquoted `*` surrounded by spaces is expanded into filenames in the current directory. To use `*` freely without quotes in **Zsh**, add a `noglob` alias to your `~/.zshrc`:

```zsh
alias caltrust='noglob caltrust'
alias ct='noglob caltrust'
```

## License
This project is licensed under the [MIT License](LICENSE).
