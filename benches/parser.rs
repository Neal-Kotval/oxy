use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use oxy::frontend::lexer::tokenize;
use oxy::frontend::parser::parse;

const SAMPLE_PROGRAM: &str = "\
// Elementwise tensor demo
let a = tensor([1, 2, 3, 4]);
let b = tensor([5, 6, 7, 8]);
let c = (a + b) * 2.5e-1;
print(c);
";

fn bench_parser(c: &mut Criterion) {
    let mut group = c.benchmark_group("parser");

    let sample_tokens = tokenize(SAMPLE_PROGRAM).tokens;
    group.throughput(Throughput::Bytes(SAMPLE_PROGRAM.len() as u64));
    group.bench_function("parse_sample_program", |b| {
        b.iter(|| parse(black_box(&sample_tokens)));
    });

    let large_program = SAMPLE_PROGRAM.repeat(900);
    let large_tokens = tokenize(&large_program).tokens;
    group.throughput(Throughput::Bytes(large_program.len() as u64));
    group.bench_function("parse_large_program_100kb", |b| {
        b.iter(|| parse(black_box(&large_tokens)));
    });

    group.bench_function("lex_and_parse_large_100kb", |b| {
        b.iter(|| {
            let lex = tokenize(black_box(&large_program));
            parse(black_box(&lex.tokens))
        });
    });

    group.finish();
}

criterion_group!(benches, bench_parser);
criterion_main!(benches);
