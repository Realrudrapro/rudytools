# ADR 0001: Rust workspace and native egui desktop

- Status: Accepted
- Date: 2026-12-23

## Context

RudyTools is a multi-product desktop ecosystem that needs independent product ownership, shared
local-first infrastructure, and a native interface. The initial repository contains no legacy
code to preserve.

## Decision

Use a Cargo workspace with an eframe/egui native desktop shell. Shared contracts and utilities
live in independently addressable crates. Add product packages only as their milestones begin;
do not represent planned product functionality with placeholder implementations.

## Consequences

The desktop shell can compile and evolve before any product ships. The root lockfile and shared
workspace dependency declarations keep builds reproducible. Product crates must depend inward
on shared crates and must not depend on the desktop executable or one another.
