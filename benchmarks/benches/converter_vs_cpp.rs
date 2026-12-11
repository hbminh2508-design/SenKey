// SenKey - Rust vs C++ UVConverter 1.1.3b Charset Throughput Benchmark
// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use senkey_converter::{convert_bytes, Charset, ConvertOptions};
use senkey_cpp_ref::{
    cpp_uvconv_convert, CppVnConvOptions, CHARSET_TCVN3, CHARSET_UNIUTF8, CHARSET_VIQR,
    CHARSET_VNIWIN,
};

fn build_sample_payload() -> String {
    let sample = "Cộng hòa xã hội chủ nghĩa Việt Nam — Độc lập, Tự do, Hạnh phúc. \
                  Tiếng Việt chuẩn Unicode dựng sẵn chuyển sang TCVN3, VNI-Win và VIQR. ";
    sample.repeat(16)
}

fn bench_converter_comparison(c: &mut Criterion) {
    let payload = build_sample_payload();
    let bytes = payload.as_bytes();
    let pairs = [
        (
            "utf8_to_vniwin",
            Charset::Utf8,
            Charset::VniWin,
            CHARSET_UNIUTF8,
            CHARSET_VNIWIN,
        ),
        (
            "utf8_to_tcvn3",
            Charset::Utf8,
            Charset::Tcvn3,
            CHARSET_UNIUTF8,
            CHARSET_TCVN3,
        ),
        (
            "utf8_to_viqr",
            Charset::Utf8,
            Charset::Viqr,
            CHARSET_UNIUTF8,
            CHARSET_VIQR,
        ),
    ];

    let mut group = c.benchmark_group("converter_throughput");
    group.throughput(Throughput::Bytes(bytes.len() as u64));

    for (label, rust_from, rust_to, cpp_from, cpp_to) in pairs {
        group.bench_function(format!("rust_{label}"), |b| {
            let opts = ConvertOptions::default();
            b.iter(|| convert_bytes(rust_from, rust_to, black_box(bytes), &opts));
        });

        group.bench_function(format!("cpp_{label}"), |b| {
            let opts = CppVnConvOptions {
                viqr_esc: true,
                ..Default::default()
            };
            b.iter(|| cpp_uvconv_convert(cpp_from, cpp_to, black_box(bytes), opts));
        });
    }

    group.finish();
}

criterion_group!(benches, bench_converter_comparison);
criterion_main!(benches);
