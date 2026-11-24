# Light v2

## Introduction

Light is my pet project I've been working on and off for a long time. It is a path tracer (mainly) that I use to experiment with different approaches for work division and acceleration structures.

The project is written in Rust and is divided into several crates, as described below.

### Ilios

The main library with all the logic for the rendering workflows: path tracing, tile-based work division, acceleration structures (BVH with SAH build), and built-in demo scenes (Cornell box, etc.). Rendering is parallelized with rayon.

### Ilios-types

A dependency-free crate with the core shared types: camera, color, geometry primitives, and render sections.

### Kosmos

Scene loading support: parsing scene JSON files and zip archives (including embedded resources) into the types from ilios-types.

### Photon

A simple CLI frontend for faster testing, which exposes various parameters to modify the rendering behavior and writes out PNG images.

### Prism

A native GUI frontend for experimentation. It currently renders a demo scene and shows the result in a separate window; at some point it should allow modification of scenes in real time. Note that prism is excluded from the workspace, so it is built on its own (e.g. `cargo run` from inside `prism/`).

### Screen

An SDL2 frontend. This has not received too much support in a while so I might consider deprecating it.

### Ilios-wasm

A wasm compatible build that exposes a simple API to trigger the rendering.

## Compiling

To compile this project, you need to have the latest version of the Rust programming language installed.

The crates are a Cargo workspace, so `cargo build` from the repository root builds most of them. Prism is excluded from the workspace and is built from its own directory.
