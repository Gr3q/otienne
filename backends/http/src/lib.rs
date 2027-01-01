#[allow(clippy::all, clippy::pedantic)]
mod generated;

pub use generated::*;

fn invalid_problem() -> Problem {
    Problem {
        r#type: String::new(),
        title: String::new(),
        status: 0,
        detail: None,
        code: ErrorCode::Other(String::new()),
        retry_after: None,
        fields: None,
        additional_properties: indexmap::IndexMap::new(),
    }
}

pub(crate) async fn parse_problem_response(
    response: reqwest::Response,
) -> Result<Problem, oas3_gen_support::DiagnosticsError> {
    match <reqwest::Response as oas3_gen_support::Diagnostics<Problem>>::json_with_diagnostics(
        response,
    )
    .await
    {
        Ok(problem) => Ok(problem),
        Err(oas3_gen_support::DiagnosticsError::DeserializationError { .. }) => {
            Ok(invalid_problem())
        }
        Err(error) => Err(error),
    }
}
