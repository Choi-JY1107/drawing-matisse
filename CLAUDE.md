# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Matisse is a web app that converts photographs into line-art SVG drawings. It uses a Rust/WASM image processing pipeline with a vanilla JS frontend.

## Architecture

Two independent packages in a monorepo:

- **`lineart-wasm/`** — Rust crate compiled to WebAssembly via `wasm-pack`. Contains the entire image processing pipeline in `src/lib.rs`:
  - Pipeline steps (exposed via `process_step`): decode → grayscale → gaussian blur → Sobel edge detection → (optional NMS thinning) → connected components → polyline tracing with split → RDP simplification → top-N selection → Catmull-Rom to cubic Bézier → SVG output
  - Steps 3–5 return base64 PNG debug images; steps 6–9 return SVG strings
  - Modules within lib.rs: `image_processing`, `edge_detection`, `thinning`, `contour`, `simplify`, `selection`, `bezier`, `svg`, `debug_output`

- **`web/`** — Vite + vanilla JS frontend. Loads the WASM package directly from `../../lineart-wasm/pkg/`. UI is Korean/English bilingual. Has a debug mode for stepping through pipeline stages one at a time.

## Build & Dev Commands

### WASM (requires wasm-pack)
```bash
cd lineart-wasm
wasm-pack build --target web    # outputs to pkg/
```

### Web frontend
```bash
cd web
npm install
npm run dev      # Vite dev server
npm run build    # production build to dist/
```

### Full rebuild
Build WASM first, then start the web dev server — the web app imports directly from `lineart-wasm/pkg/`.

## Key Details

- Vite config allows filesystem access to parent directory (`fs.allow: ['..']`) and excludes `lineart-wasm` from dependency optimization, since it's a local WASM package
- The `process_step` function is the single WASM entry point — it takes raw image bytes, a step number (3–9), and all parameters, returning either a base64 PNG string or SVG markup
- No test framework is configured for either package
- Rust profile uses `opt-level = "s"` and LTO for small WASM binary size
