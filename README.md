# rustchain
 This project is a simple implementation of a blockchain, like Bitcoin. The goal is to create an educational project that can show how a blockchain operates at a basic level

It is a personal project under development, it is not a product.

# RustChain

RustChain is a simple, educational blockchain implementation written in Rust. It is inspired by [Bitcoin](https://bitcoin.org) and aims to demonstrate the core concepts of how a blockchain works at a basic level.

## Features

- Simple proof-of-work mechanism
- Block structure with timestamp, hash, previous hash, and data
- Chain validation
- Mining simulation

## Purpose

This project is designed for learning and experimentation. It is **not intended for production use**.  
Its goal is to help developers understand:

- How blocks are linked in a blockchain
- How hashes and proof-of-work secure the chain
- How transactions (or data) are added and validated

## Getting Started

### Requirements

- Rust
- Cargo package manager

### Build and Run

```bash
git clone https://github.com/shernandezg27/rustchain.git
cd rustchain
cargo run
```