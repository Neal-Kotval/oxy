use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use oxy::frontend::lexer::tokenize;

const SAMPLE_PROGRAM: &str = "\
// Elementwise tensor demo
let a = tensor([1, 2, 3, 4]);
let b = tensor([5, 6, 7, 8]);
let c = (a + b) * 2.5e-1;
print(c);
";

fn bench_lexer(c: &mut Criterion) {
    let mut group = c.benchmark_group("lexer");

    group.throughput(Throughput::Bytes(SAMPLE_PROGRAM.len() as u64));
    group.bench_function("sample_program", |b| {
        b.iter(|| tokenize(black_box(SAMPLE_PROGRAM)));
    });

    // ~100 KiB realistic program to measure sustained throughput.
    let large_program = SAMPLE_PROGRAM.repeat(900);
    group.throughput(Throughput::Bytes(large_program.len() as u64));
    group.bench_function("large_program_100kb", |b| {
        b.iter(|| tokenize(black_box(&large_program)));
    });

    group.finish();
}

criterion_group!(benches, bench_lexer);
criterion_main!(benches);
