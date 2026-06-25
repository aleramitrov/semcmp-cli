//! Semantic version parsing and precedence comparison.

use std::cmp::Ordering;
use std::fmt;

/// A parsed semantic version.
#[derive(Debug, Clone, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<Identifier>,
    pub build: Vec<String>,
}

/// One dot-separated pre-release identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identifier {
    Numeric(u64),
    Alpha(String),
}

/// Reasons a version string can fail to parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingComponent,
    ExtraComponent,
    InvalidNumber(String),
    LeadingZero(String),
    EmptyIdentifier,
    InvalidIdentifier(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "version is empty"),
            ParseError::MissingComponent => write!(f, "expected three numeric components"),
            ParseError::ExtraComponent => write!(f, "too many numeric components"),
            ParseError::InvalidNumber(value) => write!(f, "invalid number {value:?}"),
            ParseError::LeadingZero(value) => write!(f, "leading zero in {value:?}"),
            ParseError::EmptyIdentifier => write!(f, "empty identifier"),
            ParseError::InvalidIdentifier(value) => write!(f, "invalid identifier {value:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl Version {
    /// Parse a semantic version string.
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(ParseError::Empty);
        }
        let (core_and_pre, build_raw) = match trimmed.split_once('+') {
            Some((left, right)) => (left, Some(right)),
            None => (trimmed, None),
        };
        let (core, pre_raw) = match core_and_pre.split_once('-') {
            Some((left, right)) => (left, Some(right)),
            None => (core_and_pre, None),
        };
        let mut parts = core.split('.');
        let major = parse_core_number(parts.next().ok_or(ParseError::MissingComponent)?)?;
        let minor = parse_core_number(parts.next().ok_or(ParseError::MissingComponent)?)?;
        let patch = parse_core_number(parts.next().ok_or(ParseError::MissingComponent)?)?;
        if parts.next().is_some() {
            return Err(ParseError::ExtraComponent);
        }
        let pre = match pre_raw {
            Some(raw) => parse_pre(raw)?,
            None => Vec::new(),
        };
        let build = match build_raw {
            Some(raw) => parse_build(raw)?,
            None => Vec::new(),
        };
        Ok(Self {
            major,
            minor,
            patch,
            pre,
            build,
        })
    }
}

/// Parse a semantic version string.
pub fn parse_version(input: &str) -> Result<Version, ParseError> {
    Version::parse(input)
}

fn parse_core_number(raw: &str) -> Result<u64, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::MissingComponent);
    }
    if !raw.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidNumber(raw.to_string()));
    }
    if raw.len() > 1 && raw.starts_with('0') {
        return Err(ParseError::LeadingZero(raw.to_string()));
    }
    raw.parse::<u64>()
        .map_err(|_| ParseError::InvalidNumber(raw.to_string()))
}

fn parse_pre(raw: &str) -> Result<Vec<Identifier>, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::EmptyIdentifier);
    }
    raw.split('.').map(parse_pre_identifier).collect()
}

fn parse_pre_identifier(raw: &str) -> Result<Identifier, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::EmptyIdentifier);
    }
    if !valid_identifier_chars(raw) {
        return Err(ParseError::InvalidIdentifier(raw.to_string()));
    }
    if raw.chars().all(|c| c.is_ascii_digit()) {
        if raw.len() > 1 && raw.starts_with('0') {
            return Err(ParseError::LeadingZero(raw.to_string()));
        }
        let number = raw
            .parse::<u64>()
            .map_err(|_| ParseError::InvalidNumber(raw.to_string()))?;
        return Ok(Identifier::Numeric(number));
    }
    Ok(Identifier::Alpha(raw.to_string()))
}

fn parse_build(raw: &str) -> Result<Vec<String>, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::EmptyIdentifier);
    }
    raw.split('.')
        .map(|part| {
            if part.is_empty() {
                return Err(ParseError::EmptyIdentifier);
            }
            if !valid_identifier_chars(part) {
                return Err(ParseError::InvalidIdentifier(part.to_string()));
            }
            Ok(part.to_string())
        })
        .collect()
}

fn valid_identifier_chars(value: &str) -> bool {
    value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

impl Ord for Identifier {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Identifier::Numeric(left), Identifier::Numeric(right)) => left.cmp(right),
            (Identifier::Numeric(_), Identifier::Alpha(_)) => Ordering::Less,
            (Identifier::Alpha(_), Identifier::Numeric(_)) => Ordering::Greater,
            (Identifier::Alpha(left), Identifier::Alpha(right)) => left.cmp(right),
        }
    }
}

impl PartialOrd for Identifier {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| compare_pre(&self.pre, &other.pre))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_pre(left: &[Identifier], right: &[Identifier]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (a, b) in left.iter().zip(right.iter()) {
                let order = a.cmp(b);
                if order != Ordering::Equal {
                    return order;
                }
            }
            left.len().cmp(&right.len())
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-")?;
            for (index, identifier) in self.pre.iter().enumerate() {
                if index > 0 {
                    write!(f, ".")?;
                }
                match identifier {
                    Identifier::Numeric(value) => write!(f, "{value}")?,
                    Identifier::Alpha(value) => write!(f, "{value}")?,
                }
            }
        }
        if !self.build.is_empty() {
            write!(f, "+{}", self.build.join("."))?;
        }
        Ok(())
    }
}
