# Spectral Pathfinder 🛡️⚙️

Spectral Pathfinder is a high-performance system monitoring and network analysis tool written in **Rust**. It utilizes a futuristic Terminal UI (TUI) to provide real-time insights into your machine's health.

![Terminal UI Mockup](https://raw.githubusercontent.com/ratatui-org/ratatui/main/examples/chart.png)

## Features
- **Real-time CPU Spectrum**: Visualize CPU usage with high-fidelity charts.
- **Memory Analytics**: Direct monitoring of RAM consumption.
- **Process Oversight**: Track active system tasks.
- **Ultra-Performance**: Built with Rust for zero-cost abstractions and safety.

## Installation & Usage

To build and run this project, you need the [Rust toolchain](https://rustup.rs/) installed.

### Build
```cmd
cargo build --release
```

### Run
```cmd
cargo run --release
```

## GitHub Integration (CMD)

To add this project to your GitHub repository, run the following commands in your terminal:

```cmd
git init
git add .
git commit -m "Initialize Spectral Pathfinder - Advanced Rust TUI"
git branch -M main
gh repo create spectral-pathfinder --public --source=. --remote=origin --push
```
> [!NOTE]
> Ensure you have the [GitHub CLI (`gh`)](https://cli.github.com/) installed to use the automated repository creation command.

---
*Created with Spectral Engineering standards.*
