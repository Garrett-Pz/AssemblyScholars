//! Benchmarks specific to the AssemblyScholars fork.
//!
//! These live in their own bench target, separate from upstream's `benches/benchmark.rs`, so that
//! syncing with upstream and rebasing feature branches onto it never conflicts with them.

use std::{
    ffi::OsStr,
    fs,
    path::Path,
    sync::{atomic::AtomicUsize, Arc},
    time::{Duration, Instant},
};

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

use assembly_theory::{
    assembly::{recurse_index_search, ParallelMode},
    bounds::Bound,
    canonize::CanonizeMode,
    loader::parse_molfile_str,
    matches::Matches,
    memoize::{Cache, MemoizeMode},
    molecule::Molecule,
    state::State,
};

/// Parse all .mol files in `dataset` as [`Molecule`]s.
fn load_dataset_molecules(dataset: &str) -> Vec<Molecule> {
    let paths = fs::read_dir(Path::new("data").join(dataset)).unwrap();
    let mut mol_list: Vec<Molecule> = Vec::new();
    for path in paths {
        let name = path.unwrap().path();
        if name.extension().and_then(OsStr::to_str) == Some("mol") {
            mol_list.push(
                parse_molfile_str(
                    &fs::read_to_string(name.clone())
                        .expect(&format!("Could not read file {name:?}")),
                )
                .expect(&format!("Failed to parse {name:?}")),
            );
        }
    }
    mol_list
}

/// Benchmark the search step of [`index_search`] using the fastest options (i.e., the default
/// options).
pub fn bench_performance(c: &mut Criterion) {
    let mut bench_group = c.benchmark_group("bench_performance");

    // Define datasets.
    let datasets = [
        "checks",
        "gdb13_1201",
        "gdb17_200",
        "coconut_55",
        "coconut_220",
        "watermelon/natural-products",
        "watermelon/peptides",
        "watermelon/rings",
        "acyclic_hydrocarbons",
        // "polycyclic_hydrocarbons",
    ];

    // Run the benchmark for each dataset.
    for dataset in &datasets {
        let mol_list = load_dataset_molecules(dataset);
        bench_group.bench_with_input(
            BenchmarkId::from_parameter(dataset),
            &mol_list,
            |b, mol_list| {
                b.iter_custom(|iters| {
                    let mut total_time = Duration::new(0, 0);
                    for mol in mol_list {
                        // Precompute the molecule's matches and setup.
                        let matches = Matches::new(mol, CanonizeMode::TreeNauty);
                        let state = State::new(mol);
                        let edge_count = mol.graph().edge_count();

                        // Benchmark the search phase.
                        for _ in 0..iters {
                            let mut cache =
                                Cache::new(mol, None, MemoizeMode::CanonIndex, CanonizeMode::TreeNauty);
                            let best_index = Arc::new(AtomicUsize::from(edge_count - 1));
                            let start = Instant::now();
                            recurse_index_search(
                                mol,
                                &matches,
                                &state,
                                best_index,
                                &[Bound::Int, Bound::MatchableEdges, Bound::GreedyMatchableEdges],
                                &mut cache,
                                ParallelMode::DepthOne,
                                None,
                                None,
                            );
                            total_time += start.elapsed();
                        }
                    }
                    total_time
                });
            },
        );
    }

    bench_group.finish();
}

criterion_group! {
    name = scholars;
    config = Criterion::default().sample_size(20);
    targets = bench_performance
}
criterion_main!(scholars);
