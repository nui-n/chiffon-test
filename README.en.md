<div align="center">

# Chiffon

A lightweight and flexible GUI library

[日本語版はこちら](README.md)

</div>

---

- [Overview](#overview)
- [Design Principles](#design-principles)
- [Development](#development)
  - [Requirements](#requirements)
  - [Checking and Testing](#checking-and-testing)
  - [Building](#building)
- [Acknowledgements](#acknowledgements)
- [License](#license)

---

## Overview

Chiffon is a lightweight and flexible GUI application development library written in Rust.

Derived from GPUI, a high-performance GUI framework, Chiffon adapts it to its own design principles while aiming to provide a simple API and practical features.

## Design Principles

- **Minimal API:** Provides a simple, consistent, and intuitive API.
- **Practical Features:** Provides practical features for application development.
- **Flexible Foundation:** Provides a flexible foundation suitable for a wide range of applications.

## Development

### Requirements

- Rust toolchain (stable)
- cargo-nextest (_\*optional_)

### Checking and Testing

```bash
cargo check

cargo test

# Use cargo-nextest instead of cargo test:
cargo nextest run
cargo test --doc
```

### Building

```bash
cargo build
```

## Acknowledgements

Chiffon is derived from [GPUI](https://github.com/zed-industries/gpui), developed by [Zed Industries](https://zed.dev/).

Thanks to the developers and contributors of GPUI.

## License

Released under the [Apache License 2.0](https://choosealicense.com/licenses/apache-2.0/).
