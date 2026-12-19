//! The answers to a form as a spreadsheet file.

use std::fmt::Write as _;

use axum::{
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use domain_operations::forms::answer_text;
use persistence::tenant::TenantTx;

use crate::forms::{
    answers::responses::{READ_MAX, questions_of, readable, rows},
    policy::FormsView,
};
use crate::{error::AppError, extract::access::Permitted, http::record_id, state::AppState};

/// A cell that a spreadsheet would run as a formula is written as text instead.
fn plain_cell(value: &str) -> String {
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

fn field(value: &str) -> String {
    if value.contains(['"', '\'', ',', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// A list as CSV text: the headings first, then one line per row. A field that holds a comma, a
/// quote or a line break is quoted, and a quote inside it is doubled.
fn csv_of(headings: &[String], lines: &[Vec<String>]) -> String {
    let line = |cells: &[String]| cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(",");
    std::iter::once(line(headings))
        .chain(lines.iter().map(|l| line(l)))
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// The file name the answers are saved under.
fn file_name(form: &str) -> String {
    let mut slug = String::new();
    for c in form.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_start_matches('-').trim_end_matches('-');
    format!(
        "{}-answers.csv",
        if slug.is_empty() { "form" } else { slug }
    )
}

/// `Content-Disposition` for a download (`attachmentHeader`): names with characters outside
/// printable ASCII are offered twice, once flattened and once percent-encoded.
fn attachment_header(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if (' '..='~').contains(&c) && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

/// The answers to a form as a spreadsheet file. An anonymous form's file says who answered nothing:
/// no name, number or group, and only the day the answer came in. Text that a spreadsheet would run
/// as a formula is written as text. The application's own layer marks every answer `no-store`.
#[utoipa::path(
    get,
    path = "/v1/forms/{id}/responses.csv",
    tag = "forms",
    params(("id" = String, Path, description = "The form")),
    responses(
        (status = 200, description = "CSV, one line per response", content_type = "text/csv", body = String),
        (status = 403, description = "Not its author, a reviewer, or someone who may delete forms", body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 404, body = api_contract::Problem, content_type = "application/problem+json"),
        (status = 401, body = api_contract::Problem, content_type = "application/problem+json"),
    ),
    security(("session" = []))
)]
pub(in crate::forms) async fn csv(
    State(state): State<AppState>,
    access: Permitted<FormsView>,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    record_id(&id)?;
    let mut tx = TenantTx::begin(&state.pool, &access.workspace_id).await?;
    let conn = tx.conn();
    let form = readable(conn, &access, &id).await?;
    let found = rows(conn, &id, (READ_MAX, 0)).await?;
    let questions = questions_of(conn, &id).await?;
    tx.commit().await?;
    let labels: Vec<String> = questions
        .iter()
        .enumerate()
        .map(|(index, one)| {
            let same = questions
                .iter()
                .filter(|other| other.label == one.label)
                .count()
                > 1;
            plain_cell(&if same {
                format!("{} ({})", one.label, index + 1)
            } else {
                one.label.clone()
            })
        })
        .collect();
    let mut headings: Vec<String> = if form.anonymous {
        Vec::new()
    } else {
        ["Name", "Number", "Group", "Answered by", "Consent"]
            .map(String::from)
            .to_vec()
    };
    headings.extend(["Answered on".to_owned(), "Version".to_owned()]);
    headings.extend(labels);
    let lines: Vec<Vec<String>> = found
        .iter()
        .map(|one| {
            let mut cells = Vec::new();
            if !form.anonymous {
                cells.push(plain_cell(&one.name()));
                cells.push(plain_cell(
                    one.admission_number.as_deref().unwrap_or_default(),
                ));
                cells.push(plain_cell(one.class_name.as_deref().unwrap_or_default()));
                cells.push(plain_cell(&one.responded_by_name));
                cells.push(one.consent.clone().unwrap_or_default());
            }
            cells.push(if form.anonymous {
                one.submitted_at.chars().take(10).collect()
            } else {
                one.submitted_at.clone()
            });
            cells.push(one.version.to_string());
            cells.extend(questions.iter().map(|question| {
                plain_cell(&answer_text(question.kind, one.answers.0.get(&question.id)))
            }));
            cells
        })
        .collect();
    let body = csv_of(&headings, &lines);
    let disposition = HeaderValue::from_str(&attachment_header(&file_name(&form.name)))
        .map_err(|_| api_contract::ApiError::Internal)?;
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        body,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_named_for_the_form_and_cells_cannot_run_as_formulas() {
        assert_eq!(
            file_name("  Trip: Zoo & Park! "),
            "trip-zoo-park-answers.csv"
        );
        assert_eq!(file_name("???"), "form-answers.csv");
        assert_eq!(plain_cell("=1+1"), "'=1+1");
        assert_eq!(plain_cell("fine"), "fine");
        assert_eq!(field("a,b"), "\"a,b\"");
        assert_eq!(field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(
            csv_of(&["a".into(), "b".into()], &[vec!["1".into(), "x,y".into()]]),
            "a,b\r\n1,\"x,y\""
        );
        assert_eq!(
            attachment_header("trip-answers.csv"),
            "attachment; filename=\"trip-answers.csv\"; filename*=UTF-8''trip-answers.csv"
        );
    }
}
