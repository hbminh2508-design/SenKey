// SenKey - Rust vs C++ X-UniKey 1.0.4 Typing Latency Benchmark
// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use senkey_cpp_ref::{CppInputMethod, CppUkEngine, CHARSET_UNIUTF8};
use senkey_engine::{InputMethod, SenKeyEngine};

const CORPUS_TELEX: &str = "Tooi gox Tieesng Vieejt treen Windows 11 baengf booj gox SenKey \
    khoong caanf giaar laapj Backspace vaf hoox trowj Smart Gaming Mode choi game muwowtj maf. ";

fn bench_engine_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("engine_telex_corpus");
    group.throughput(Throughput::Bytes(CORPUS_TELEX.len() as u64));

    group.bench_function("rust_senkey_engine", |b| {
        let mut eng = SenKeyEngine::new();
        eng.set_input_method(InputMethod::Telex);
        eng.options.auto_restore_english = true;
        b.iter(|| {
            eng.reset();
            let mut changed = 0usize;
            for ch in black_box(CORPUS_TELEX).chars() {
                if eng.process_key(ch as u32).changed {
                    changed += 1;
                }
            }
            changed
        });
    });

    group.bench_function("cpp_xunikey_ref", |b| {
        let mut cpp = CppUkEngine::new();
        cpp.set_input_method(CppInputMethod::Telex);
        cpp.set_charset(CHARSET_UNIUTF8);
        cpp.set_options(true, false, false, true, true);
        b.iter(|| {
            cpp.reset();
            let mut changed = 0usize;
            for ch in black_box(CORPUS_TELEX).chars() {
                if cpp.process_key(ch as u32).changed {
                    changed += 1;
                }
            }
            changed
        });
    });

    group.finish();
}

criterion_group!(benches, bench_engine_comparison);
criterion_main!(benches);
