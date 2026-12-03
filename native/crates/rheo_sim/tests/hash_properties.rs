//! SHA-256: a property over how the input is split, and a snapshot of known digests (RQ-15).

use proptest::prelude::{any, prop_assert_eq, proptest};
use rheo_sim::hash::sha256::{Hasher, digest, hex};

proptest! {
    /// The digest does not depend on how the input arrives.
    #[test]
    fn split_updates_equal_one_pass(
        bytes in proptest::collection::vec(any::<u8>(), 0..512),
        cuts in proptest::collection::vec(any::<proptest::sample::Index>(), 0..6),
    ) {
        let mut at: Vec<usize> = cuts.iter().map(|cut| cut.index(bytes.len() + 1)).collect();
        at.sort_unstable();
        let mut hasher = Hasher::new();
        let mut rest = bytes.as_slice();
        let mut done = 0;
        for cut in at {
            let (head, tail) = rest.split_at(cut - done);
            hasher.update(head);
            rest = tail;
            done = cut;
        }
        hasher.update(rest);
        prop_assert_eq!(hasher.finish(), digest(&bytes));
    }
}

/// Digests that must not change between versions of the `sha2` crate or between platforms.
#[test]
fn known_digests() {
    let inputs: [(&str, &[u8]); 3] = [("empty", b""), ("rheo", b"rheo"), ("zeros", &[0; 64])];
    let lines: Vec<String> = inputs
        .iter()
        .map(|(name, bytes)| format!("{name} {}", hex(&digest(bytes))))
        .collect();
    insta::assert_snapshot!(lines.join("\n"));
}
