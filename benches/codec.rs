use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use bytes::{BytesMut};

use mini_redis::read_line;


fn bench_read_lines(c: &mut Criterion) {
    let mut dummy = BytesMut::from(&b"Hello World"[..]);

    let group = c.benchmark_group("Read Line");

    c.bench_function("Read Line", |b| {
        b.iter(|| read_line(black_box(&mut dummy)));
    });
}

criterion_group!(benches, bench_read_lines);
criterion_main!(benches);
