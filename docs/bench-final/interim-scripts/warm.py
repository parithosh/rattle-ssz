"""Add the WARM warm-up to a harness's measure(): WARM seconds of the operation, after validation, before any clock."""
import sys
p = sys.argv[1]; s = open(p).read()
a = '(name: &str, mut run: F) -> T {\n    let mut count = 1u64;\n'
assert s.count(a) == 1, p
s = s.replace(a, '''(name: &str, mut run: F) -> T {
    if let Ok(seconds) = std::env::var("WARM") {
        let limit = seconds.parse::<u64>().unwrap() * 1_000_000_000;
        let begin = Instant::now();
        while (begin.elapsed().as_nanos() as u64) < limit {
            black_box(run());
        }
    }
    let mut count = 1u64;
''')
open(p, 'w').write(s)
