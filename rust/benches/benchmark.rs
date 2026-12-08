use criterion::{
    criterion_group,
    criterion_main,
    Criterion,
};

use lab4::synchronization::*;
use std::time::Duration;

fn synchronization_benchmark(c: &mut Criterion) {
    let thread_count = 3;
    let iterations = 10000;

    let mut group = c.benchmark_group("Synchronization");

    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(2));
    group.measurement_time(Duration::from_secs(5));

    group.bench_function("Mutex", |b| {
        b.iter(|| {
            test_mutex(thread_count, iterations, false);
        });
    });

    group.bench_function("Semaphore", |b| {
        b.iter(|| {
            test_semaphore(thread_count, iterations, false);
        });
    });

    group.bench_function("Barrier", |b| {
        b.iter(|| {
            test_barrier(thread_count, iterations, false);
        });
    });

    group.bench_function("SpinLock", |b| {
        b.iter(|| {
            test_spin_lock(thread_count, iterations, false);
        });
    });

    group.bench_function("SpinWait", |b| {
        b.iter(|| {
            test_spin_wait(thread_count, iterations, false);
        });
    });

    group.bench_function("Monitor", |b| {
        b.iter(|| {
            test_monitor(thread_count, iterations, false);
        });
    });

    group.finish();
}

criterion_group!(benches, synchronization_benchmark);
criterion_main!(benches);