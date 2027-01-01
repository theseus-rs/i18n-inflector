use core::hint::black_box;
use criterion::{Criterion, criterion_group, criterion_main};
use i18n_inflector::{InflectionRequest, LexicalClassId, language_profile};

fn bench_profile_resolution(criterion: &mut Criterion) {
    criterion.bench_function("profile_en_us", |bencher| {
        bencher.iter(|| language_profile(black_box("en-US")));
    });
}

fn bench_verified_lexeme(criterion: &mut Criterion) {
    let Ok(profile) = language_profile("en") else {
        return;
    };
    criterion.bench_function("verified_en_child", |bencher| {
        bencher.iter(|| profile.inflect(InflectionRequest::plural(black_box("child"))));
    });
}

fn bench_productive_class(criterion: &mut Criterion) {
    let Ok(profile) = language_profile("en") else {
        return;
    };
    criterion.bench_function("class_en_regular_s", |bencher| {
        bencher.iter(|| {
            profile.inflect(
                InflectionRequest::plural(black_box("project"))
                    .lexical_class(LexicalClassId::new("regular-s")),
            )
        });
    });
}

fn bench_invariant_profile(criterion: &mut Criterion) {
    let Ok(profile) = language_profile("ja") else {
        return;
    };
    criterion.bench_function("invariant_ja", |bencher| {
        bencher.iter(|| profile.inflect(InflectionRequest::plural(black_box("猫"))));
    });
}

criterion_group!(
    benches,
    bench_profile_resolution,
    bench_verified_lexeme,
    bench_productive_class,
    bench_invariant_profile,
);
criterion_main!(benches);
