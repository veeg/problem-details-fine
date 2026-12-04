//! The macros in `crate-path-tests` expand to code that uses the `crate` path.

use crate_path_tests::{FlatProblem, InnerErrors, OuterErrors, UnitProblem, WrappedProblem};
use pdf::{ProblemDetails, ProblemSet, ProblemType};
use serde_json::json;

#[test]
fn problem_types_serialize() {
    assert_eq!(UnitProblem::STATUS, 404);
    assert_eq!(
        serde_json::to_value(UnitProblem).unwrap(),
        json!({
            "type": "tag:crate-path.test,2026:UNIT",
            "status": 404,
            "title": "Unit",
        })
    );
    let flat = FlatProblem {
        widget_id: "w-1".into(),
    };
    assert_eq!(
        serde_json::to_value(&flat).unwrap(),
        json!({
            "type": "https://crate-path.test/problems/flat",
            "status": 409,
            "title": "Flat",
            "detail": "widget `w-1` exists",
            "message": "widget `w-1` exists",
            "code": "FLAT",
            "widgetId": "w-1",
        })
    );
    assert_eq!(
        serde_json::to_value(WrappedProblem::Complex { depth: 2 }).unwrap()["reason"],
        json!({ "Complex": { "depth": 2 } })
    );
}

#[test]
fn problem_sets_delegate() {
    let error = OuterErrors::from(InnerErrors::from(UnitProblem));
    assert_eq!(ProblemSet::status(&error), 404);
    let details = ProblemDetails::from(error);
    assert_eq!(details.type_uri(), "tag:crate-path.test,2026:UNIT");
}

#[cfg(feature = "utoipa")]
#[test]
fn problem_sets_document_their_problem_types() {
    use utoipa::IntoResponses;

    let responses = serde_json::to_value(OuterErrors::responses()).unwrap();
    let statuses: Vec<_> = responses.as_object().unwrap().keys().collect();
    assert_eq!(statuses, ["400", "404", "409"]);
    let flat = &responses["409"]["content"]["application/problem+json"]["schema"];
    assert!(flat.to_string().contains("widgetId"), "{flat}");
}

#[cfg(feature = "axum")]
#[test]
fn problem_sets_are_responses() {
    use axum::response::IntoResponse;

    let response = OuterErrors::from(FlatProblem {
        widget_id: "w-1".into(),
    })
    .into_response();
    assert_eq!(response.status(), 409);
}
