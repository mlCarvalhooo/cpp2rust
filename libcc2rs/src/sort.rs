// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Exc;

// The indices of n elements in sorted order. less(i, j) is whether the element
// i goes before the element j. Equal elements keep their order.
//
// For example, for the elements 30, 10, 20 the order is 1, 2, 0.
//
// It merges sorted runs of 1, 2, 4... elements. The sorts of Rust can't be used,
// as they can't stop when the comparison throws.
pub(crate) fn sorted_order(
    n: usize,
    less: impl Fn(usize, usize) -> Result<bool, Exc>,
) -> Result<Vec<usize>, Exc> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut run = 1;
    while run < n {
        let mut merged = Vec::with_capacity(n);
        for pair in order.chunks(2 * run) {
            let (mut left, mut right) = pair.split_at(run.min(pair.len()));
            while !left.is_empty() && !right.is_empty() {
                let smaller = if less(right[0], left[0])? {
                    &mut right
                } else {
                    &mut left
                };
                merged.push(smaller[0]);
                *smaller = &smaller[1..];
            }
            merged.extend(left);
            merged.extend(right);
        }
        order = merged;
        run *= 2;
    }
    Ok(order)
}
