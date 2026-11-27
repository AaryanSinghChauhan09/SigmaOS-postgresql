# SigmaOS-postgresql — Agent Guidelines

## Component Purpose
PostgreSQL connection config manager and DSN builder in Rust.

## Principles Applied
- Single Responsibility
- Error Handling
- Memory Safety
- Safe Concurrency

## Do Not
- Use unsafe code
- Hardcode credentials
- Skip error handling

## Testing
Run: cargo test
