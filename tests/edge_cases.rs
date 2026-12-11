use semcmp::Version;
use std::cmp::Ordering;

fn v(input: &str) -> Version {
    Version::parse(input).expect("valid test version")
}

#[test]
fn build_metadata_does_not_change_order() {
    assert_eq!(v("1.2.3+linux").cmp(&v("1.2.3+windows")), Ordering::Equal);
}

#[test]
fn shorter_prerelease_sorts_lower_when_prefix_matches() {
    assert_eq!(v("1.0.0-alpha").cmp(&v("1.0.0-alpha.1")), Ordering::Less);
}

#[test]
fn large_numeric_identifiers_are_rejected() {
    assert!(Version::parse("1.2.3-18446744073709551616").is_err());
}
