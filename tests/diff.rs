use myers_diff::*;

fn lines(s: &str) -> Vec<&str> { s.lines().collect() }

fn lcs_len(a: &[&str], b: &[&str]) -> usize {
    let mut t = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..a.len() { for j in 0..b.len() {
        t[i + 1][j + 1] = if a[i] == b[j] { t[i][j] + 1 } else { t[i][j + 1].max(t[i + 1][j]) };
    }}
    t[a.len()][b.len()]
}

#[test]
fn identical_inputs_have_no_changes() {
    let a = lines("a\nb\nc");
    assert!(diff(&a, &a).iter().all(|e| matches!(e, Edit::Equal(..))));
    assert_eq!(unified(&a, &a, "x", "y", 3), "");
}

#[test]
fn classic_paper_example_is_minimal() {
    let a: Vec<char> = "ABCABBA".chars().collect();
    let b: Vec<char> = "CBABAC".chars().collect();
    let d = diff(&a, &b).iter().filter(|e| !matches!(e, Edit::Equal(..))).count();
    assert_eq!(d, 5);
}

#[test]
fn empty_sides() {
    let a: Vec<&str> = vec![];
    let b = lines("x\ny");
    assert_eq!(diff(&a, &b), vec![Edit::Insert(0), Edit::Insert(1)]);
    assert_eq!(diff(&b, &a), vec![Edit::Delete(0), Edit::Delete(1)]);
    assert!(diff::<&str>(&[], &[]).is_empty());
}

#[test]
fn random_scripts_are_valid_and_minimal() {
    let mut seed = 12345u64;
    let mut rnd = |n: u64| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) % n };
    let alphabet = ["a", "b", "c", "d"];
    for _ in 0..300 {
        let a: Vec<&str> = (0..rnd(12)).map(|_| alphabet[rnd(4) as usize]).collect();
        let b: Vec<&str> = (0..rnd(12)).map(|_| alphabet[rnd(4) as usize]).collect();
        let edits = diff(&a, &b);
        assert_eq!(apply(&b, &edits), b);
        let old: Vec<&str> = edits.iter().filter_map(|e| match *e {
            Edit::Equal(i, _) | Edit::Delete(i) => Some(a[i]), _ => None }).collect();
        assert_eq!(old, a);
        let equal = edits.iter().filter(|e| matches!(e, Edit::Equal(..))).count();
        assert_eq!(equal, lcs_len(&a, &b));
    }
}

#[test]
fn unified_output_format() {
    let a = lines("1\n2\n3\n4\n5\n6\n7\n8\n9\n10");
    let b = lines("1\n2\n3\n4\nfive\n6\n7\n8\n9\n10");
    let expected = "--- old\n+++ new\n@@ -2,7 +2,7 @@\n 2\n 3\n 4\n-5\n+five\n 6\n 7\n 8\n";
    assert_eq!(unified(&a, &b, "old", "new", 3), expected);
}

#[test]
fn distant_changes_make_separate_hunks() {
    let a: Vec<String> = (1..=30).map(|i| i.to_string()).collect();
    let mut b = a.clone();
    b[1] = "x".into();
    b[28] = "y".into();
    let (ar, br): (Vec<&str>, Vec<&str>) = (a.iter().map(|s| s.as_str()).collect(), b.iter().map(|s| s.as_str()).collect());
    assert_eq!(unified(&ar, &br, "a", "b", 1).matches("@@ -").count(), 2);
}
