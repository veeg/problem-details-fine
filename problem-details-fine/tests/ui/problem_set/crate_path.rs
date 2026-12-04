use problem_details_fine::{problem_set, problem_type};

#[problem_type(type = "tag:x.test,2025:A", status = NOT_FOUND, title = "A")]
struct A;

#[problem_set(crate = "not a path")]
enum NotAPath {
    A(A),
}

#[problem_set(crate = "::problem_details_fine", crate = "::problem_details_fine")]
enum Twice {
    A(A),
}

fn main() {}
