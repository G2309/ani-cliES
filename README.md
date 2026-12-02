# anicli-es v2

Cliente para ver anime desde terminal o rofi, escrito en Rust.

## Uso

```
anicli-es "naruto"
anicli-es --rofi "naruto"
anicli-es --term
```

## Probar

```
cargo test
cargo clippy -- -D warnings
cargo fmt --check
nix develop
nix build
```

`nix build` compila el binario y corre `cargo test`.
