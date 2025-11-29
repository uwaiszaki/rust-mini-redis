use criterion::{black_box, Criterion, criterion_group, criterion_main};

fn parse_resp(buf: &[u8]) -> usize {
    buf.len()
}

fn bench_parse_resp(c: &mut Criterion) {
    c.bench_function("parse_resp", |b| {
        b.iter(|| parse_resp(black_box(b"hello\r\n")))
    });
}

criterion_group!(benches, bench_parse_resp);
criterion_main!(benches);