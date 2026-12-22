# StackPass

Gestor de contraseñas de escritorio para Windows que funciona sin conexión. Todas las contraseñas se guardan en un único archivo cifrado, la **bóveda**, que se abre con una contraseña maestra. Toma la idea de KeePass y la reduce a lo que se usa a diario.

> **En desarrollo.** Todavía no hay ninguna versión utilizable. No guardes aquí contraseñas que no tengas también en otro sitio.

## Documentación

- [Funcionalidades](docs/funcionalidades.md): qué hace la aplicación y contra qué protege.
- [Estructura](docs/estructura.md): cómo se construye.
- [Decisiones](docs/decisiones.md): por qué se elige cada opción.
- [Desarrollo](docs/desarrollo.md): fases y avance.

## Compilar

Hacen falta [Rust](https://rustup.rs) y las Build Tools de C++ de Visual Studio. La versión de Rust está fijada en `rust-toolchain.toml` y `rustup` la instala sola.

```powershell
cargo run -p stackpass
```

La primera prueba de la interfaz, hecha con Slint y descartada, se conserva para comparar: `cargo run -p stackpass-slint`.

Comprobaciones:

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## Autoría y licencia

Copyright (C) 2026 Alejandro ([alegonzjur](https://github.com/alegonzjur))

StackPass es software libre, distribuido bajo la licencia [GPL-3.0-only](LICENSE) y sin ninguna garantía.

La interfaz usa [egui](https://github.com/emilk/egui), bajo licencia MIT o Apache 2.0.
