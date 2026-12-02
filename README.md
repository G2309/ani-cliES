# anicli-es v2

Cliente para ver anime desde terminal o rofi. Reescritura en Rust de la v1 en Python.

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

`nix build` también corre `cargo test`. Mientras el esqueleto esté incompleto, los
tests fallan con `not yet implemented` hasta reemplazar cada `todo!()`.
