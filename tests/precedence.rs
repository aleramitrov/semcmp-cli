use semcmp::{ParseError, Version};
use std::cmp::Ordering;

fn v(input: &str) -> Version {
    Version::parse(input).expect("valid test version")
}

#[test]
fn compares_numeric_components() {
    assert_eq!(v("1.2.3"), v("1.2.3"));
    assert_eq!(v("1.10.0").cmp(&v("1.2.0")), Ordering::Greater);
    assert_eq!(v("2.0.0").cmp(&v("10.0.0")), Ordering::Less);
}

#[test]
fn prerelease_has_lower_precedence() {
    assert_eq!(v("1.0.0-alpha").cmp(&v("1.0.0")), Ordering::Less);
    assert_eq!(v("1.0.0").cmp(&v("1.0.0-rc.1")), Ordering::Greater);
}

#[test]
fn numeric_identifiers_sort_before_alpha() {
    assert_eq!(v("1.0.0-1").cmp(&v("1.0.0-alpha")), Ordering::Less);
    assert_eq!(v("1.0.0-alpha.1").cmp(&v("1.0.0-alpha")), Ordering::Greater);
}

#[test]
fn build_metadata_is_ignored() {
    assert_eq!(v("1.2.3+linux").cmp(&v("1.2.3+windows")), Ordering::Equal);
    assert_eq!(v("1.2.3+linux"), v("1.2.3+windows"));
}

#[test]
fn rejects_invalid_core_numbers() {
    assert_eq!(Version::parse("1.2"), Err(ParseError::MissingComponent));
    assert_eq!(
        Version::parse("1.02.3"),
        Err(ParseError::LeadingZero("02".to_string()))
    );
    assert_eq!(
        Version::parse("1.2.3.4"),
        Err(ParseError::ExtraComponent)
    );
}

#[test]
fn rejects_invalid_identifiers() {
    assert_eq!(Version::parse("1.2.3-"), Err(ParseError::EmptyIdentifier));
    assert_eq!(
        Version::parse("1.2.3-01"),
        Err(ParseError::LeadingZero("01".to_string()))
    );
    assert_eq!(
        Version::parse("1.2.3-alpha_1"),
        Err(ParseError::InvalidIdentifier("alpha_1".to_string()))
    );
}

#[test]
fn displays_normalized_version() {
    assert_eq!(
        v("1.2.3-alpha.1+build.7").to_string(),
        "1.2.3-alpha.1+build.7"
    );
}
