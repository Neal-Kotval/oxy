# oxy — Numerical Computing Language & GPU Compiler

## Vision

Build a small, open-source numerical programming language inspired by JAX and Triton. The language expresses mathematical computations naturally, compiles them into optimized GPU kernels, and eventually supports transformations such as automatic differentiation and vectorization.

This is a learning-first passion project. Prefer understandable implementations, small reviewable PRs, explicit architectural decisions, correctness, high performance, and reproducible experiments over speculative abstractions.

## Target Developer Experience (v0.1)

```text
let a = tensor([1, 2, 3, 4]);
let b = tensor([5, 6, 7, 8]);
let c = (a + b) * 2;
print(c);
```

```sh
oxy run examples/add.oxy --device cpu
oxy run examples/add.oxy --device metal
# [12, 16, 20, 24]
```

Longer-term (post-v0.1):

```text
fn loss(w, x, y) {
    return mean((x @ w - y) ** 2);
}
let gradient = grad(loss, arg=0);
```

## Architecture

```mermaid
flowchart TD
    A[Source language] --> B[Lexer and parser]
    B --> C[Arena AST and semantic checks]
    C --> D[Tensor IR]
    D --> E[Graph optimization and fusion]
    E --> F[Metal source generation]
    F --> G[Metal runtime]
    E --> H[CPU reference evaluator]
```

## Anti-Slop Engineering Rules

1. **No speculative abstractions:** Do not build multi-backend traits, unused IR fields, or generic frameworks before a concrete need exists.
2. **Decision Gate before every phase:** Lock data layouts, syntax, and semantics in an ADR under [docs/decisions/](./docs/decisions/) before writing code.
3. **One focused PR per slice:** Each PR has a clear goal, explicit non-goals, error/edge-case tests, and (for hot paths) allocation notes + `criterion` benchmarks.
4. **Plan v0.1 PR-by-PR; keep v0.2+ coarse:** Do not over-design Milestones 4–5 until we have real Metal execution and benchmark data from v0.1.

---

## v0.1 Roadmap (PR-by-PR)

### Phase 1: Language Frontend & CPU Reference (Milestone 1)
*Goal: a runnable v0.1 language on CPU that serves as our ground-truth answer key, with zero panics on bad input.*

- **Decision Gate:** [ADR-0001](./docs/decisions/0001-v0.1-frontend-and-foundations.md) (approved) — flat `Vec` + `u32` ID arenas internally, S-expr + box-drawing tree views externally, `f32` everywhere, immutable variables with shadowing, handwritten `rustc`-style diagnostics (with note to revisit later), `criterion` for benchmarks.
- [ ] **PR `feat/diagnostics` & `feat/lexer`** *(or combined if small — confirm before coding)*:
  - Zero-allocation `Copy` tokens (`Token { kind: TokenKind, span: Span }` with `u32` byte offsets).
  - Tokens for v0.1: `let`, `print`, `tensor`, identifiers, numbers, `+ - * / = ( ) [ ] , ;`, `//` comments, `Eof`.
  - Handwritten `rustc`-style line/column + `^^^` snippet error renderer (zero external crates).
  - Unit tests (UTF-8 spans, edge cases, malformed input) + `criterion` throughput benchmark.
  - *Non-goals:* parsing, number-to-`f32` conversion, functions, multidimensional syntax.
- [ ] **PR `feat/parser-ast`**:
  - Handwritten Pratt parser populating a flat arena AST (`Vec<Expr>`, `Vec<Stmt>` with `u32` IDs).
  - Supports `let` bindings, `print(...)`, `tensor([...])`, binary `+ - * /`, unary `-`, grouping `(...)`.
  - Both human-readable AST views: compact S-expression formatter (for tests) and box-drawing tree formatter (`--dump-ast`).
  - Parse error recovery/reporting with spans; zero panics on malformed tokens.
- [ ] **PR `feat/cpu-eval`**:
  - Direct CPU reference evaluator for `f32` scalars and 1D `f32` tensors.
  - Equal-shape elementwise `+ - * /`, unary `-`, scalar↔tensor broadcasting, immutable variable environment with shadowing.
  - Clear diagnostics for undefined variables, shape mismatches, division edge cases, and invalid arguments.
  - CLI `oxy run <file> --device cpu` and `--dump-ast`, plus `examples/add.oxy`.

**Phase 1 Acceptance:** `oxy run examples/add.oxy --device cpu` prints `[12, 16, 20, 24]`. Invalid syntax, unknown variables, and mismatched shapes produce clean underlined diagnostics rather than panics.

---

### Phase 2: Learn Metal Independently (Milestone 0)
*Goal: gain direct, measured intuition for Apple Metal before generating GPU code from our compiler.*

- **Decision Gate (ADR-0002):** Choose maintained Rust Metal bindings (`objc2-metal` vs. alternatives) and GPU timing methodology (warmup, command-buffer completion sync, separate compile vs. kernel vs. end-to-end timings).
- [ ] **PR `exp/metal-vec-add`**:
  - Standalone Metal `f32` vector-add dispatched from Rust.
  - Verified against CPU reference across lengths including non-multiples of threadgroup size (`0`, `1`, `17`, `1023`, `1_000_000`).
  - Timings and hardware context logged in [DEVLOG.md](./DEVLOG.md).
- [ ] **PR `exp/metal-matmul`**:
  - Naive `f32` matrix multiplication on Metal, followed by a tiled threadgroup-memory version.
  - CPU-verified with documented floating-point tolerance; GFLOP/s and memory-reuse impact recorded in [DEVLOG.md](./DEVLOG.md).

---

### Phase 3: Tensor IR & Semantics-Preserving Passes (Milestone 2)
*Goal: decouple mathematical operations from source syntax so graphs can be validated, inspected, and optimized.*

- **Decision Gate (ADR-0003):** Tensor IR node layout (SSA-style flat `Vec<Node>` + `NodeId(u32)`), shape representation, and IR invariants (acyclic, topologically ordered, validated shapes).
- [ ] **PR `feat/tensor-ir`**:
  - Lower arena AST into typed Tensor IR with shape inference and graph validation.
  - Human-readable IR printer (`oxy run --dump-ir`).
  - IR-level CPU evaluator verified to match the AST CPU evaluator on all test cases.
- [ ] **PR `feat/ir-passes`**:
  - First clean, semantics-preserving passes (e.g., dead-code elimination, exact constant folding).
  - Tests asserting identical numerical outputs before and after optimization.

---

### Phase 4: Metal Codegen & Elementwise Fusion (Milestone 3 / v0.1 Complete)
*Goal: compile fused elementwise graphs to MSL and run them on Apple Silicon with verified CPU agreement.*

- **Decision Gate (ADR-0004):** Elementwise fusion rules, MSL codegen conventions, in-process pipeline cache keys, buffer lifetime/reuse strategy, and CPU↔GPU floating-point tolerance policy (no silent fast-math).
- [ ] **PR `feat/msl-codegen`**:
  - Pure Tensor IR → Metal Shading Language (MSL) generator with bounds checks for arbitrary tensor lengths.
  - `--dump-msl` CLI flag and portable snapshot tests (runs in Linux CI too).
- [ ] **PR `feat/metal-runtime`**:
  - Metal buffer allocation, MSL compilation + in-process pipeline cache, threadgrid dispatch, and readback.
  - `--device metal` support and CPU-vs-Metal differential test suite.
- [ ] **PR `feat/elementwise-fusion`**:
  - Fuse contiguous elementwise chains into a single MSL kernel dispatch.
  - `--no-fusion` CLI flag for A/B comparison.
  - Benchmark comparing fused vs. unfused (compile time, kernel time, end-to-end latency) recorded in [DEVLOG.md](./DEVLOG.md).

**v0.1 Acceptance:** `examples/add.oxy` runs on both `--device cpu` and `--device metal`, produces matching results within documented tolerance, and fused GPU execution runs the arithmetic chain in a single compute dispatch.

---

### Phase 5: Local Web Compiler Explorer (`oxy serve` / v0.1.5)
*Goal: an interactive local web playground (Godbolt-style) that visualizes every real stage of the `oxy` compiler pipeline and runs live CPU vs. Metal benchmarks.*

- **Decision Gate (ADR-0005):** Choose the lightweight local HTTP server approach, minimal frontend stack (zero-bloat HTML/CSS/JS vs. tiny framework), and JSON API contract between `oxy serve` and the UI.
- [ ] **PR `feat/explorer-api`**:
  - Structured JSON output for every compiler stage (tokens, AST, Tensor IR before/after fusion, generated MSL, diagnostics, CPU/Metal results and timings).
  - Local `oxy serve` command serving the API and static UI on `127.0.0.1`.
- [ ] **PR `feat/explorer-ui`**:
  - Split-pane web UI: `oxy` code editor with sample presets on the left; live inspection tabs (Tokens, AST, Tensor IR, Generated Metal, Output & CPU-vs-Metal Timings) on the right, plus a toggle for fusion on/off.

**Phase 5 Acceptance:** Running `oxy serve` opens a local Compiler Explorer where editing `oxy` code updates every pipeline tab live and shows real CPU vs. Metal (fused vs. unfused) timings.

---

### Future Notes / Known Technical Debt to Revisit Post-v0.1
- **Diagnostics renderer:** v0.1 uses a lightweight handwritten `rustc`-style snippet renderer (zero dependencies). Once multi-span diagnostics (e.g., highlighting two conflicting tensor definitions at once) become important, consider replacing the renderer with a dedicated crate such as `ariadne` or `miette`.

---

## Post-v0.1 Milestones (Coarse by Design)

### Milestone 4: Numerical Compiler Depth
Multidimensional tensors, strides, general broadcasting, reductions, matrix multiplication, transpose, and reshape. Lower-level Kernel IR for indexing/loops, tiled matmul codegen, vectorization, buffer reuse, and kernel autotuning (always keeping a verified fallback).

### Milestone 5: JAX-Like Transformations
Pure functions, reverse-mode automatic differentiation (`grad`) verified against finite differences, shape-specialized compilation/caching (`jit`), batching (`vmap`), and training a small linear regression model and MLP in `oxy`.

### Explicitly Out of Scope for v0.1
Distributed execution, automatic sharding, CUDA/non-Metal backends, quantization, transformer inference, and Python/Rust bindings.

## Learning Resources
- [Crafting Interpreters](https://craftinginterpreters.com/) (Ch. 4–8) — scanning, parsing, and evaluation.
- [Simple but Powerful Pratt Parsing](https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html) — precedence parsing in Rust.
- [Flattening ASTs](https://www.cs.cornell.edu/~asampson/blog/flattening.html) — why flat `Vec` + index arenas beat pointer trees.
- [Apple Metal: Performing Calculations on a GPU](https://developer.apple.com/documentation/metal/performing_calculations_on_a_gpu) — Metal compute fundamentals.
- [Making Deep Learning Go Brrrr From First Principles](https://horace.io/brrr_intro.html) — memory bandwidth vs. compute and why kernel fusion matters.
- [micrograd](https://github.com/karpathy/micrograd) — reverse-mode automatic differentiation.
- [JAX Autodidax](https://docs.jax.dev/en/latest/autodidax.html) — how `jit`, `grad`, and `vmap` work internally.
