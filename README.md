# Advent of Code

A collection of solutions for [Advent of Code](https://adventofcode.com/). Exploring different languages/approaches every year.

## Table of Contents

- [Overview](#overview)
- [2026: Rust](#2026-rust)
- [2025: Mojo](#2025-mojo)
- [2024: Java](#2024-java)
- [2023: Java (Belated, starting in 2026)](#2023-java-belated-starting-in-2026)

---

## Overview

| Year | Language | Build / Environment | Directory |
| :---: | :--- | :--- | :--- |
| **[2026](#2026-rust)** | Rust (Edition 2024) | Cargo, Nix Flake (`direnv`) | [`2026/`](2026/) |
| **[2025](#2025-mojo)** | Mojo (`0.26.x`) | Pixi (`osx-arm64`) | [`2025/aoc_mojo/`](2025/aoc_mojo/) |
| **[2024](#2024-java)** | Java | Standalone `javac` / `java` | [`2024/12/`](2024/12/) |
| **[2023](#2023-java-belated-starting-in-2026)** | Java 25 | Gradle 8, JUnit 5, Nix Flake (`direnv`) | [`2023/`](2023/) |

---

## 2026: Rust

Implemented as a standard Cargo crate [`aoc2026`](2026/Cargo.toml) with zero external crate dependencies, a macro-driven CLI runner in [`src/main.rs`](2026/src/main.rs), and per-day integration tests in [`tests/`](2026/tests/).

### Goals

1. I just want to write more Rust
2. Get used to writing tests and TDD

### Running & Testing

```bash
nix develop               # or `direnv allow`
cargo run -- 01           # runs both parts using inputs/day01/real.txt
cargo test                # run all tests
cargo test --test day01   # run a single day's tests
```

## 2025: Mojo

Solutions written in [Mojo](https://www.modular.com/mojo) using a [Pixi](https://pixi.sh/) workspace ([`2025/aoc_mojo/pixi.toml`](2025/aoc_mojo/pixi.toml)) pinned to the Modular MAX nightly channel (`osx-arm64`). Covers all 12 days of AoC 2025, including a few alternative/optimized Part 2 implementations.

### Goals

1. Try out Mojo
2. Upcoming internship will require good familiarity with Python — Mojo is close enough
3. Get more familiar with borrowing semantics

### Running

```bash
pixi install
cd 01
pixi run --manifest-path ../pixi.toml mojo secret-entrance.mojo
```

## 2024: Java

Self-contained, single-file Java solutions organized under [`2024/12/<DD>/`](2024/12/). Each class reads its input file (`data.txt`, `data1.txt`, or `data`) from its own directory and invokes Part 1 or Part 2 from `main`.

### Goals

1. Prep for CS102 (Java) finals

### Running

```bash
java HistorianHysteria.java
```

## 2023: Java (Belated, starting in 2026)

Structured as a Java 25 Gradle library project ([`2023/lib/build.gradle`](2023/lib/build.gradle)) with Guava, Apache Commons Math, and JUnit Jupiter 5 tests. Solutions are exercised and run directly via JUnit test classes using [`TestLoader`](2023/lib/src/test/java/aoc2023/TestLoader.java) to load classpath inputs from `lib/src/test/resources/day<DD>/`.

### Goals

1. Upcoming job interviews require Java and familiarity with TDD

### Running & Testing

```bash
nix develop                             # or `direnv allow`
gradle test                             # run all tests (prints real.txt outputs)
gradle test --tests aoc2023.Day01Test   # run a single day's tests
```
