# ⚡ Bloom Rust Utilities CLI

A compiled, blazingly fast command-line developer utility written in Rust. It performs portion forecasting estimations, safety buffer calculations, and carbon footprint methane offset conversions for the **Bloom** platform.

## 🚀 Key Features
* **Zero Dependency Overhead**: Pure Rust implementation with zero external crates for instant compilation.
* **Microsecond Latency**: Compiles to raw native machine code, running calculations under a single millisecond.
* **Dual Operation Mode**: Run in **Interactive Menu Shell Mode** or **Direct Command CLI Mode**.

---

## 📦 Installation & Build

### 1. Install Rust (if not already installed)
To compile this project, install the Rust compiler toolchain:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
*Restart your terminal after installation completes.*

### 2. Build the Project
Clone or navigate to the directory and run Cargo (Rust's build manager):
```bash
cd bloom-rust-utils
cargo build --release
```
*This compiles the optimized production binary inside `./target/release/`.*

---

## 💻 How to Run

### Interactive Menu Mode
Run the compiled binary directly without arguments:
```bash
./target/release/bloom-rust-utils
```

### Direct Command Mode (CLI Integration)
Integrate Bloom calculation logic directly into shell workflows:

#### 1. Calculate Portions Forecast
Calculates expected student portion demand including the `+7% No Child Hungry` safety buffer:
```bash
# Usage: ./bloom-rust-utils forecast <attendance> [menu_factor]
./target/release/bloom-rust-utils forecast 120 1.05
```

#### 2. Convert Food Waste to Carbon Offsets
Convert kilograms of organic waste to CO₂e avoided and landfill space saved:
```bash
# Usage: ./bloom-rust-utils offset <weight_kg>
./target/release/bloom-rust-utils offset 48.5
```

---
Created by **Nithin Selvaraj** 🌿
