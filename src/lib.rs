//! Myers' O(ND) shortest-edit-script diff and a unified-diff renderer.

use std::fmt::Write;

/// One step of an edit script. Indices are zero-based line numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Line `a` of the old text equals line `b` of the new text.
    Equal(usize, usize),
    /// Line `a` of the old text was deleted.
    Delete(usize),
    /// Line `b` of the new text was inserted.
    Insert(usize),
}

/// Computes a shortest edit script turning `a` into `b`.
pub fn diff<T: PartialEq>(a: &[T], b: &[T]) -> Vec<Edit> {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let max = n + m;
    let offset = max;
    // v[k + offset] = furthest x reached on diagonal k (k = x - y).
    let mut v = vec![0isize; (2 * max + 2) as usize];
    let mut trace: Vec<Vec<isize>> = Vec::new();

    'search: for d in 0..=max {
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            let idx = (k + offset) as usize;
            let mut x = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
                v[idx + 1] // move down: insertion
            } else {
                v[idx - 1] + 1 // move right: deletion
            };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x >= n && y >= m {
                break 'search;
            }
            k += 2;
        }
    }

    // Walk the trace backwards to recover the path.
    let mut edits = Vec::new();
    let (mut x, mut y) = (n, m);
    for d in (0..trace.len() as isize).rev() {
        let v = &trace[d as usize];
        let k = x - y;
        let idx = (k + offset) as usize;
        let prev_k = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = v[(prev_k + offset) as usize];
        let prev_y = prev_x - prev_k;
        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            edits.push(Edit::Equal(x as usize, y as usize));
        }
        if d > 0 {
            if x == prev_x {
                edits.push(Edit::Insert(prev_y as usize));
            } else {
                edits.push(Edit::Delete(prev_x as usize));
            }
        }
        x = prev_x;
        y = prev_y;
    }
    edits.reverse();
    edits
}

/// Renders an edit script as a unified diff with `context` lines around changes.
/// Returns an empty string when the inputs are identical.
pub fn unified(a: &[&str], b: &[&str], old_name: &str, new_name: &str, context: usize) -> String {
    let edits = diff(a, b);
    let changed: Vec<usize> = edits
        .iter()
        .enumerate()
        .filter(|(_, e)| !matches!(e, Edit::Equal(..)))
        .map(|(i, _)| i)
        .collect();
    if changed.is_empty() {
        return String::new();
    }

    // Group changes into hunks: ranges of edit indices, merged when contexts touch.
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for &i in &changed {
        let start = i.saturating_sub(context);
        let end = (i + context + 1).min(edits.len());
        match ranges.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => ranges.push((start, end)),
        }
    }

    let mut out = format!("--- {old_name}\n+++ {new_name}\n");
    for (start, end) in ranges {
        let slice = &edits[start..end];
        let old_len = slice.iter().filter(|e| !matches!(e, Edit::Insert(_))).count();
        let new_len = slice.iter().filter(|e| !matches!(e, Edit::Delete(_))).count();
        // Line numbers of the hunk start (1-based; 0 when the side is empty).
        let first_old = slice.iter().find_map(|e| match e {
            Edit::Equal(i, _) | Edit::Delete(i) => Some(*i + 1),
            _ => None,
        });
        let first_new = slice.iter().find_map(|e| match e {
            Edit::Equal(_, j) | Edit::Insert(j) => Some(*j + 1),
            _ => None,
        });
        let old_start = first_old.unwrap_or_else(|| prior_count(&edits[..start], true));
        let new_start = first_new.unwrap_or_else(|| prior_count(&edits[..start], false));
        let _ = writeln!(
            out,
            "@@ -{},{} +{},{} @@",
            old_start,
            old_len,
            new_start,
            new_len
        );
        for e in slice {
            match *e {
                Edit::Equal(i, _) => { let _ = writeln!(out, " {}", a[i]); }
                Edit::Delete(i) => { let _ = writeln!(out, "-{}", a[i]); }
                Edit::Insert(j) => { let _ = writeln!(out, "+{}", b[j]); }
            }
        }
    }
    out
}

/// Number of old (or new) lines consumed by `edits`; used for empty-side hunks.
fn prior_count(edits: &[Edit], old: bool) -> usize {
    edits
        .iter()
        .filter(|e| match e {
            Edit::Equal(..) => true,
            Edit::Delete(_) => old,
            Edit::Insert(_) => !old,
        })
        .count()
}

/// Applies an edit script to `a`/`b`, returning the reconstructed new text lines.
pub fn apply<'a>(b: &[&'a str], edits: &[Edit]) -> Vec<&'a str> {
    edits
        .iter()
        .filter_map(|e| match *e {
            Edit::Equal(_, j) | Edit::Insert(j) => Some(b[j]),
            Edit::Delete(_) => None,
        })
        .collect()
}
