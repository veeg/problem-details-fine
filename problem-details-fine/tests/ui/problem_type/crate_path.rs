use problem_details_fine::problem_type;

#[problem_type(crate = "not a path", type = "tag:x.test,2025:A", status = NOT_FOUND, title = "A")]
struct NotAPath;

#[problem_type(crate = ::problem_details_fine, type = "tag:x.test,2025:B", status = NOT_FOUND, title = "B")]
struct NotAString;

#[problem_type(
    crate = "::problem_details_fine",
    crate = "::problem_details_fine",
    type = "tag:x.test,2025:C",
    status = NOT_FOUND,
    title = "C"
)]
struct Twice;

#[problem_type(crate = "::missing", type = "tag:x.test,2025:D", status = NOT_FOUND, title = "D")]
struct Unresolved;

fn main() {}
