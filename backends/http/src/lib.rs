#[allow(clippy::all, clippy::pedantic)]
mod generated;

pub use generated::*;

fn invalid_problem(status: i64) -> Problem {
    Problem {
        r#type: "about:blank".to_string(),
        title: "Invalid problem response".to_string(),
        status,
        detail: None,
        instance: None,
        retry_after: None,
        fields: None,
        additional_properties: indexmap::IndexMap::new(),
    }
}

pub(crate) async fn parse_problem_response(
    response: reqwest::Response,
) -> Result<Problem, oas3_gen_support::DiagnosticsError> {
    let status = i64::from(response.status().as_u16());
    match <reqwest::Response as oas3_gen_support::Diagnostics<Problem>>::json_with_diagnostics(
        response,
    )
    .await
    {
        Ok(problem) => Ok(problem),
        Err(oas3_gen_support::DiagnosticsError::DeserializationError { .. }) => {
            Ok(invalid_problem(status))
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn article_state_patch_distinguishes_absent_and_null_progress() {
        let absent = ArticleStatePatch {
            read_later: Some(true),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&absent).expect("serialize absent progress"),
            json!({"readLater": true})
        );

        let clear = ArticleStatePatch {
            progress: Some(None),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&clear).expect("serialize cleared progress"),
            json!({"progress": null})
        );

        let set = ArticleStatePatch {
            progress: Some(Some(ReadingProgress {
                position: "p_1".to_string(),
                updated_at: "2026-01-05T10:00:00Z".parse().expect("timestamp"),
            })),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&set).expect("serialize progress"),
            json!({"progress": {"position": "p_1", "updatedAt": "2026-01-05T10:00:00Z"}})
        );
    }

    #[test]
    fn response_models_tolerate_additive_fields_enums_and_capabilities() {
        let state: ArticleState = serde_json::from_value(json!({
            "readingState": "unread",
            "readLater": false,
            "starred": false,
            "dismissed": false,
            "futureField": true
        }))
        .expect("unknown response fields are ignored");
        assert_eq!(state.reading_state, ReadingState::Unread);

        let unknown_state: ArticleState = serde_json::from_value(json!({
            "readingState": "futureState",
            "readLater": false,
            "starred": false,
            "dismissed": false
        }))
        .expect("unknown response reading state is tolerated");
        assert_eq!(unknown_state.reading_state, ReadingState::Unknown);

        let patch = ArticleStatePatch {
            reading_state: Some(ReadingStateInput::Read),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&patch).expect("serialize closed request reading state"),
            json!({"readingState": "read"})
        );

        let job: RefreshJob =
            serde_json::from_value(json!({"jobId": "job_1", "status": "futureStatus"}))
                .expect("unknown enum values are mapped");
        assert_eq!(job.status, RefreshJobStatus::Unknown);

        let capabilities: Capabilities = serde_json::from_value(json!({
            "capabilities": {
                "deltaSync": {"available": true},
                "futureCapability": {"available": false}
            }
        }))
        .expect("unknown capability ids are retained");
        assert_eq!(
            capabilities
                .capabilities
                .delta_sync
                .as_ref()
                .map(|capability| capability.available),
            Some(true)
        );
        assert!(
            capabilities
                .capabilities
                .additional_properties
                .contains_key("futureCapability")
        );
    }

    #[test]
    fn multi_value_query_parameters_use_comma_separated_encoding() {
        let articles = ListArticlesRequestQuery {
            reading_state: Some(
                [
                    ReadingStateInput::Unread,
                    ReadingStateInput::InProgress,
                    ReadingStateInput::Read,
                ]
                .into_iter()
                .collect(),
            ),
            fields: Some(
                [
                    ListArticlesRequestQueryField::ArticleId,
                    ListArticlesRequestQueryField::SourceId,
                    ListArticlesRequestQueryField::Title,
                ]
                .into_iter()
                .collect(),
            ),
            ..Default::default()
        };
        assert_eq!(
            serde_html_form::to_string(&articles).expect("encode article query"),
            "readingState=unread%2CinProgress%2Cread&sort=publishedAt&order=desc&fields=articleId%2CsourceId%2Ctitle"
        );

        let changes = GetChangesRequestQuery {
            types: Some(vec![
                GetChangesRequestQueryType::Subscriptions,
                GetChangesRequestQueryType::Content,
                GetChangesRequestQueryType::State,
            ]),
            ..Default::default()
        };
        assert_eq!(
            serde_html_form::to_string(&changes).expect("encode changes query"),
            "types=subscriptions%2Ccontent%2Cstate"
        );
    }
}
