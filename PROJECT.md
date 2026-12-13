# oxy — Numerical Computing Language & GPU Compiler

## Vision

Build a small, open-source numerical programming language inspired by JAX and Triton. The language expresses mathematical computations naturally, compiles them into optimized GPU kernels, and eventually supports transformations such as automatic differentiation and vectorization.

This is a learning-first passion project, not a startup. Novelty and beating established frameworks are not requirements. Prefer understandable implementations, incremental milestones, correctness, high performance, and reproducible experiments.

## Example Developer Experience

The following syntax is provisional, not an existing implementation:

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

Eventually:

```text
fn loss(w, x, y) {
    return mean((x @ w - y) ** 2);
}
let gradient = grad(loss, arg=0);
```

The long-term goal is to transform functions and compile their resulting computations, rather than merely dispatch a fixed collection of prewritten kernels.

## Architecture

```mermaid
flowchart TD
    A[Source language] --> B[Lexer and parser]
    B --> C[AST and semantic analysis]
    C --> D[Tensor IR]
    D --> E[Graph optimization and transformations]
    E --> F[Kernel IR and scheduling]
    F --> G[Metal source generation]
    G --> H[Metal runtime]
    E --> I[CPU reference evaluator]
```

- **Frontend:** tokenize source, parse expressions and statements, resolve variables, report errors with source locations.
- **Tensor IR:** represent operations, shapes, dtypes, and dependencies independently of source syntax.
- **Graph optimizer:** simplify expressions, remove unused operations, and fuse compatible elementwise operations.
- **Kernel IR:** represent indexing, loops, loads, stores, and parallel execution; introduce tiles later.
- **Metal backend:** generate Metal Shading Language (MSL), compile pipelines, and dispatch kernels.
- **Runtime:** own buffers, track execution dependencies, and synchronize when results are needed.
- **CPU evaluator:** straightforward reference implementation for correctness testing, not initially a native-code compiler.

## Technology Choices

- Rust for compiler, CLI, and runtime (current stable toolchain).
- Handwritten lexer and Pratt parser initially.
- Custom IR; avoid LLVM, MLIR, and XLA initially to learn the underlying concepts.
- Apple Metal as the first GPU target; investigate maintained Rust bindings such as `objc2-metal` before committing.
- Python/NumPy as an optional independent test oracle; JAX as a later comparison.
- Cargo tests for correctness; Criterion or a small dedicated harness for benchmarks.

These are starting decisions, not permanent constraints. The Metal backend requires a compatible Mac; CPU tests remain portable.

## Milestones

### Milestone 0: Learn Metal independently
- [ ] Write a vector-add kernel and dispatch it from a Rust host.
- [ ] Check results against a CPU implementation, including lengths not divisible by the threadgroup size.
- [ ] Learn buffers, command queues, pipelines, thread grids, and threadgroups.
- [ ] Implement naive matrix multiplication, then a tiled version.
- [ ] Record timings and explain the effect of memory reuse.

### Milestone 1: Language and CPU execution
- [ ] Implement tokens, source spans, and lexer errors.
- [ ] Parse numeric literals, identifiers, parentheses, arithmetic, `let` statements, and `print` calls.
- [ ] Implement precedence and unary minus.
- [ ] Evaluate scalar expressions and variables on CPU.
- [ ] Add one-dimensional `f32` tensors, equal-shape elementwise arithmetic, and scalar broadcasting.
- [ ] Add shape validation and clear diagnostics.

**Acceptance:** Run the example above on CPU and get the expected output. Invalid syntax, unknown variables, and incompatible shapes produce errors rather than panics.

### Milestone 2: Tensor IR
Lower expressions into a typed, acyclic graph with explicit node IDs, shapes, and operation kinds:

```text
%0 = input a : tensor<4xf32>
%1 = input b : tensor<4xf32>
%2 = add %0, %1
%3 = constant 2.0
%4 = mul %2, %3
return %4
```

- [ ] Lower AST into IR.
- [ ] Validate dependencies and infer shapes.
- [ ] Evaluate IR on CPU.
- [ ] Add an IR dump command or flag.

### Milestone 3: Generated GPU execution (v0.1)
- [ ] Generate MSL for supported elementwise operations.
- [ ] Compile generated source and cache pipeline objects in-process.
- [ ] Allocate and bind buffers, dispatch threads, and retrieve output.
- [ ] Implement bounds checks for arbitrary supported tensor lengths.
- [ ] Fuse a chain of elementwise operations into one kernel where legal.
- [ ] Compare CPU and GPU outputs with documented floating-point tolerances.
- [ ] Provide a CLI flag to dump generated MSL and disable fusion.

**Acceptance:** The sample program runs on CPU and Metal, produces matching results, and fused GPU execution uses one compute dispatch for the arithmetic chain.

### Milestone 4: Numerical compiler depth
Add multidimensional tensors, strides, broadcasting, reductions, matrix multiplication, transpose, and reshape. Introduce a lower-level IR for indexing and loops. Implement tiled matrix multiplication and experiment with threadgroup sizes, vectorization, buffer reuse, and kernel autotuning. Keep a correct fallback for each optimization.

### Milestone 5: JAX-like transformations
- Pure functions and function calls with well-defined semantics.
- Reverse-mode automatic differentiation validated against finite differences and a reference framework.
- Shape-specialized compilation and caching (`jit`-like interface).
- `vmap`-like batching transformations.
- Train a small linear regression model, then an MLP using the language itself.

### Long-term experiments (out of scope for v0.1)
Distributed execution, automatic sharding, CUDA or other backends, quantization, transformer inference, visual compiler explorer, and Python/Rust bindings.

## Learning Resources
- [Crafting Interpreters](https://craftinginterpreters.com/) — scanning, parsing, and evaluation.
- [Apple Metal](https://developer.apple.com/metal/) — GPU execution and shading language.
- [Triton tutorials](https://triton-lang.org/main/getting-started/tutorials/index.html) — kernel design and tiling.
- [micrograd](https://github.com/karpathy/micrograd) — reverse-mode differentiation.
- [tinygrad](https://github.com/tinygrad/tinygrad) — computation graphs and code generation.
- [JAX documentation](https://docs.jax.dev/) — function transformations.
- [Halide](https://halide-lang.org/) — separating algorithms from schedules.
