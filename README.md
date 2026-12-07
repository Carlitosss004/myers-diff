# myers-diff (`mdiff`)

A small unified-diff tool written in Rust with no dependencies, built around one idea: **Myers' O(ND) algorithm** for finding a *shortest edit script* between two texts. It is the same algorithm that powers `git diff`. The cost scales with the number of differences D, not with the size of the inputs, so similar files diff very quickly.

## Install / run

```
cargo build --release
./target/release/mdiff [-U N] OLD NEW
```

`-U N` sets the number of context lines (default 3). Exit status follows `diff(1)`: 0 identical, 1 different, 2 error.

## Example

```
$ printf 'apple\nbanana\ncherry\ndate\nelder\nfig\ngrape\n' > a.txt
$ printf 'apple\nblueberry\ncherry\ndate\nelder\nfig\ngrape\nhoneydew\n' > b.txt
$ mdiff -U 1 a.txt b.txt
--- a.txt
+++ b.txt
@@ -1,3 +1,3 @@
 apple
-banana
+blueberry
 cherry
@@ -7,1 +7,2 @@
 grape
+honeydew
```

## Tests

```
cargo test
```

Tests include the worked example from Myers' paper (`ABCABBA` → `CBABAC`, D = 5), and 300 randomized cases that check the script reproduces both inputs and that the number of kept lines equals the longest common subsequence (i.e. the script is minimal).

## Design

- `diff` is generic over any `PartialEq` slice. It walks the edit graph diagonal by diagonal, saving a snapshot of the frontier array per round `d`, then backtracks through those snapshots to recover the path (memory O(D·(N+M))).
- `unified` turns the edit script into hunks: changes whose context windows touch are merged, and `@@` headers are computed from the edit counts.
- Lines are compared as plain strings; no heuristics or whitespace options.

## License

MIT


---
<sub>Part of my daily project series, built autonomously with Ponos and Claude Code.</sub>
