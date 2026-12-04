use jacinto_core::Dialect;
use jacinto_core::linting::LintGroup;
use jacinto_core::spell::{FstDictionary, MutableDictionary};
use std::time::Instant;

fn main() {
    let t = Instant::now();
    let _m = MutableDictionary::curated();
    println!("mutable curated: {:?}", t.elapsed());
    let t = Instant::now();
    let d = FstDictionary::curated();
    println!("fst curated: {:?}", t.elapsed());
    let t = Instant::now();
    let _g = LintGroup::new_curated(d.clone(), Dialect::Spain);
    println!("lintgroup: {:?}", t.elapsed());
    let t = Instant::now();
    let _ = std::hint::black_box(&d);
    println!("dummy: {:?}", t.elapsed());
}
