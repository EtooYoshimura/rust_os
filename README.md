# rust_os

Минимальное ядро операционной системы на Rust.

## Что реализовано

- freestanding Rust kernel
- `#![no_std]`
- `#![no_main]`
- загрузка через `bootloader`
- создание bootable image через `bootimage`
- вывод текста в VGA text buffer
- минимальный аналог `printf` через `print!` / `println!`

## Требования

- Ubuntu 24.04
- Rust nightly
- Cargo
- QEMU
- bootimage

## Установка инструментов

```bash
sudo apt update
sudo apt install -y qemu-system-x86 build-essential curl git

rustup component add rust-src
rustup component add llvm-tools-preview
cargo install bootimage

## Сборка
cargo bootimage

## Запуск
qemu-system-x86_64 \
  -drive format=raw,file=target/x86_64-rust_os/debug/bootimage-rust_os.bin \
  -display curses

## Ожидаемый вывод
Hello from Rust kernel!
This is printf-like output.
Number: 42
Hex address: 0xb8000
