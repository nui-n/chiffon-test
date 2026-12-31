<div align="center">

# Chiffon

アプリケーション開発のための柔軟な GUI ライブラリ

[Available in English](README.en.md)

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

Chiffon は、Rust 製の軽量で柔軟な GUI アプリケーション開発ライブラリです。

パフォーマンスに優れた Chiffon を独自の方針に沿って調整し、シンプルな API と実用的な機能の充実を目指しています。

## Design Principles

- **Minimal API:** シンプルで一貫性のある直感的な API を提供します。
- **Practical Features:** アプリケーション開発に役立つ実用的な機能を提供します。
- **Flexible Foundation:** 幅広い用途に対応できる柔軟な基盤を提供します。

## Development

### Requirements

- Rust toolchain (stable)
- cargo-nextest (_\*任意_)

### Checking and Testing

```sh
cargo check

cargo test

# cargo-nextest を使う場合
cargo nextest run
cargo test --doc
```

### Building

```sh
cargo build
```

## Acknowledgements

Chiffon は、[Zed Industries](https://zed.dev/) が開発する [GPUI](https://github.com/zed-industries/gpui) から派生したプロジェクトです。

GPUI の開発者および貢献者に感謝します。

## License

[Apache License 2.0](https://choosealicense.com/licenses/apache-2.0/) のもとで公開されています。
