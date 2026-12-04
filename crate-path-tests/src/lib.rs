//! Problem types and problem sets in a crate where `::problem_details_fine` does not resolve.
//!
//! The dependency on `problem-details-fine` has the name `pdf`. Thus, each macro needs the `crate` argument. This
//! crate also re-exports `pdf` under another name, as a crate that wraps `problem-details-fine` does.
#![allow(dead_code)]

/// A re-export of `problem-details-fine`, as a crate that wraps it would have.
pub mod reexport {
    pub use pdf as problem_details;
}

use pdf::{problem_set, problem_type};

/// No extension members. The path is the renamed dependency.
#[problem_type(crate = "::pdf", type = "tag:crate-path.test,2026:UNIT", status = NOT_FOUND, title = "Unit")]
#[derive(Debug)]
pub struct UnitProblem;

/// Flattened extension members, a detail, a duplicate of the detail and a fixed member. The path is a re-export.
#[problem_type(
    crate = "crate::reexport::problem_details",
    type = "https://crate-path.test/problems/flat",
    status = CONFLICT,
    title = "Flat",
    detail = "widget `{widget_id}` exists",
    detail_duplicate = "message",
    fixed(
        /// The legacy error code.
        code: &str = "FLAT",
    ),
)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct FlatProblem {
    /// The widget id.
    pub widget_id: String,
}

/// An enum, nested under the `reason` member.
#[problem_type(
    crate = "crate::reexport::problem_details",
    type = "tag:crate-path.test,2026:WRAPPED",
    status = 400,
    title = "Wrapped",
    wrap = "reason"
)]
#[derive(Debug)]
pub enum WrappedProblem {
    Simple,
    Complex { depth: u8 },
}

/// A problem set. The path is the renamed dependency.
#[problem_set(crate = "::pdf")]
#[derive(Debug)]
pub enum InnerErrors {
    Unit(UnitProblem),
}

/// A problem set with a nested problem set and `documents(...)`. The path is a re-export.
#[problem_set(documents(WrappedProblem), crate = "crate::reexport::problem_details")]
#[derive(Debug)]
pub enum OuterErrors {
    Flat(FlatProblem),
    Inner(InnerErrors),
}
