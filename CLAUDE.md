# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Matisse is a web app that converts photographs into line-art SVG drawings. It uses a Rust/WASM image processing pipeline with a TypeScript frontend.

## Architecture

Two independent packages in a monorepo, both organized with clean architecture (domain / application / infrastructure layers):

### `core/` — Rust WASM crate

```
src/
  lib.rs                    # Module declarations only
  domain/                   # Pure algorithms (no WASM/IO dependencies)
    point.rs                  Point struct (shared across all modules)
    preprocessing/            이미지 → 에지 맵
      blur.rs                   grayscale, gaussian blur
      edge.rs                   Sobel edge detection
      thinning.rs               Zhang-Suen, NMS, erosion
    tracing/                  에지 맵 → 폴리라인
      contour.rs                connected components, polyline tracing
      simplify.rs               RDP simplification, curvature filter
      selection.rs              top-N polyline selection
    rendering/                폴리라인 → SVG
      bezier.rs                 Catmull-Rom → cubic Bézier
      svg.rs                    SVG string generation
  application/
    pipeline.rs               process_image + process_step orchestration
  infrastructure/
    wasm_bindings.rs          #[wasm_bindgen] entry points, console_log
    decode.rs                 image decode + resize (image crate I/O)
    debug_output.rs           PNG/base64 encoding, debug visualization
```

Pipeline steps (3–9): blur → Sobel → thinning → components → trace → RDP → top-N → Bézier → SVG.
Steps 3–5 return base64 PNG; steps 6–9 return SVG strings.

### `front/` — Vite + TypeScript frontend

```
src/
  main.ts                   # Entry point: initWasm + event binding
  domain/
    types.ts                  PipelineParams, AppState interfaces
    constants.ts              step names/descriptions
  application/
    state.ts                  app state object
    pipeline.ts               runNextStep, runFinalStep, resetSteps
  infrastructure/
    wasm.ts                   WASM init + typed process_step wrapper
    file.ts                   file reading, preview, quality options
  ui/
    dom.ts                    typed DOM element references
    status.ts                 showStatus, updateDebugUI, delay
    params.ts                 getParameters, setupParamListener
  wasm.d.ts                 WASM module type declarations
```

## Build & Dev Commands

### WASM (requires wasm-pack)
```bash
cd core
wasm-pack build --target web      # outputs to pkg/
```

### Web frontend
```bash
cd front
npm install
npm run dev      # Vite dev server
npm run build    # production build to dist/
npx tsc --noEmit # type check only
```

### Full rebuild
Build WASM first, then start the web dev server — the web app imports directly from `core/pkg/`.

## Key Details

- Clean architecture layers: domain (pure logic) → application (orchestration) → infrastructure (external I/O, WASM bindings)
- Vite config (`vite.config.ts`) allows filesystem access to parent directory (`fs.allow: ['..']`) and excludes `core` from dependency optimization
- The `process_step` WASM function is the single entry point — wrapped with TypeScript types in `infrastructure/wasm.ts`
- No test framework is configured for either package
- Rust profile uses `opt-level = "s"` and LTO for small WASM binary size
- TypeScript strict mode enabled; Vite handles transpilation via esbuild
