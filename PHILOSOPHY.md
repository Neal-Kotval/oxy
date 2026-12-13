# The `oxy` Philosophy

> **Designed for the machine. Legible to the human by craft.**

Most numerical frameworks either hide the hardware behind layers of dynamic Python magic, or force humans to write raw, verbose GPU shaders by hand. `oxy` takes a different stance:

When there is a real trade-off between syntactic convenience and mechanical sympathy — CPU cache locality, zero-copy parsing, GPU memory bandwidth, native `f32` math, pure dataflow graphs — **the machine wins**. Human readability and usability are earned *on top*, through clean mathematical syntax, clear diagnostics, visual IR/AST views, and an interactive Compiler Explorer, without ever weakening the underlying representation.

---

## The Four Pillars

### 1. Machine-First, Legible by Craft
- **What we do:** Design every compiler and runtime data structure for the hardware first — flat contiguous `Vec` arenas indexed by `u32` IDs, zero-allocation `Copy` tokens sliced from source bytes, contiguous tensor buffers, and fused GPU kernels.
- **How humans stay in the loop:** Build clean, zero-compromise views on top of those flat structures (compact S-expressions for tests, box-drawing trees for `--dump-ast`, readable Tensor IR dumps, and the local `oxy serve` Compiler Explorer).
- **What we say NO to:** Pointer-chasing `Box<Expr>` trees or per-token `String` heap allocations just because they are marginally quicker to type on day one.

### 2. Hardware-Honest Math
- **What we do:** Keep the surface language clean and mathematical (`let c = (a + b) * 2;`), while keeping semantics truthful to Apple Silicon GPUs — `f32` native compute, immutable bindings that lower cleanly into acyclic dataflow graphs, and elementwise kernel fusion because memory bandwidth dominates raw FLOPs.
- **What we say NO to:** Pretending a GPU is a dynamic Python interpreter (arbitrary in-place mutation, hidden type coercions, or implicit `f64` math that Metal hardware cannot execute natively).

### 3. Glass-Box, Zero Magic
- **What we do:** Build every compiler layer in small, readable Rust — lexer, Pratt parser, Tensor IR, graph optimizer, Metal Shading Language (MSL) generator, and Metal runtime — so every transformation from source bytes to GPU threads is inspectable.
- **What we say NO to:** Hiding core compiler logic behind LLVM, MLIR, or XLA black boxes. If a layer cannot be clearly explained and inspected, it does not belong in `oxy`.

### 4. Earned Abstractions & Measured Proof
- **What we do:** Solve the concrete problem in front of us cleanly, verify every GPU kernel against a simple CPU ground-truth oracle, and back every performance claim with reproducible `criterion` or synchronized GPU measurements (separating compile time, kernel execution time, and end-to-end latency).
- **What we say NO to:** Speculative "pluggable multi-backend" frameworks before Metal even works, silent fast-math that alters numerical semantics, or unmeasured optimization claims.

---

## Future Direction: Agent-Optimized by Construction

A surprising consequence of designing a language for machines first is that **what is great for GPUs and compilers also turns out to be great for AI coding agents**:

- **Explicit, pure dataflow:** Immutable bindings and explicit tensor shapes eliminate hidden global state and "spooky action at a distance." Both GPU compilers and coding agents reason far more reliably when math is pure and local.
- **Small, uniform grammar:** Fewer special cases and one canonical way to express each operation reduce ambiguity and syntax/semantic failure modes.
- **Deterministic, machine-readable compiler feedback:** Exact byte spans, clear shape mismatch diagnostics, and deterministic stage dumps (`--dump-ast`, `--dump-ir`, `--dump-msl`, and structured JSON in `oxy serve`) give both humans and agents exact ground truth instead of guesswork.
- **Sub-second feedback loops:** A fast, data-oriented Rust frontend paired with a CPU reference oracle and automated benchmarks enables tight generate → compile → verify → measure loops.

As `oxy` matures beyond v0.1, leaning into **first-class agent ergonomics** (structured JSON diagnostics, canonical formatting, deterministic IR/MSL inspection, and verifiable performance contracts) is a natural extension of designing for machines — both silicon and agents.
