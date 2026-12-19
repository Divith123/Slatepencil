//! Fee lines for each class, and the amounts families owe when the institution starts using
//! Slatepencil.

use std::collections::HashMap;

use domain_operations::bulk::{
    DUES_MAX_ROWS, DueToAdd, FEES_MAX_ROWS, FeeToAdd, ParsedDueRow, ParsedFeeRow, RowProblem,
    due_row, fee_row, plan_dues, plan_fees,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bulk::{
    engine::lookups::{class_finder, classes_of, students_by_number},
    engine::run::{Importer, Planned},
};
use crate::{error::AppError, extract::access::Access, shared::workspace_now};

/// The institution's currency and what day it is there.
pub(in crate::bulk) struct Money {
    currency: String,
    today: String,
}

async fn money(conn: &mut PgConnection, workspace: &str) -> Result<Money, sqlx::Error> {
    let currency: String = sqlx::query_scalar("select currency from workspace where id = $1")
        .bind(workspace)
        .fetch_one(&mut *conn)
        .await?;
    let today = workspace_now::today(conn, workspace).await?;
    Ok(Money { currency, today })
}

/// Fee lines from spreadsheet rows, each for a class or for everyone.
pub(in crate::bulk) struct Fees;

impl Importer for Fees {
    type Setup = Money;
    type Row = ParsedFeeRow;
    type Plan = Vec<FeeToAdd>;
    const KIND: &'static str = "fees";
    const NOUN: &'static str = "fees";
    const MAX_ROWS: usize = FEES_MAX_ROWS;
    const RACED: &'static str = "Someone added one of these fees while this ran. Try again.";

    async fn setup(&self, conn: &mut PgConnection, access: &Access) -> Result<Money, AppError> {
        Ok(money(conn, &access.workspace_id).await?)
    }

    fn parse(
        &self,
        money: &Money,
        raw: &Value,
        index: usize,
        year: i64,
    ) -> Result<Self::Row, RowProblem> {
        fee_row(raw, index, &money.currency, year)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        _: &Money,
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let classes = classes_of(conn, &access.workspace_id).await?;
        let have: Vec<(String, Option<String>)> =
            sqlx::query_as("select name, class_id from fee_item where workspace_id = $1")
                .bind(&access.workspace_id)
                .fetch_all(&mut *conn)
                .await?;
        let plan = plan_fees(&rows, &class_finder(&classes), &have);
        Ok(Planned {
            valid: plan.to_add.len(),
            to_create: plan.to_add.len(),
            to_write: plan.to_add.len(),
            already_there: plan.already_there,
            problems: plan.problems,
            data: plan.to_add,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        items: &Self::Plan,
    ) -> Result<usize, AppError> {
        let done = sqlx::query(
            "insert into fee_item (id, workspace_id, class_id, name, amount, due_date)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[],
                                  $4::text[], $5::bigint[], $6::date[])",
        )
        .bind((0..items.len()).map(|_| Uuid::new_v4().to_string()).collect::<Vec<_>>())
        .bind(&access.workspace_id)
        .bind(items.iter().map(|i| i.class_id.clone()).collect::<Vec<_>>())
        .bind(items.iter().map(|i| i.name.clone()).collect::<Vec<_>>())
        .bind(items.iter().map(|i| i.amount).collect::<Vec<_>>())
        .bind(items.iter().map(|i| i.due_date.clone()).collect::<Vec<_>>())
        .execute(conn)
        .await?;
        Ok(usize::try_from(done.rows_affected()).unwrap_or(usize::MAX))
    }
}

/// What students owe from before the institution used Slatepencil, by admission number.
pub(in crate::bulk) struct Dues;

impl Importer for Dues {
    type Setup = Money;
    type Row = ParsedDueRow;
    type Plan = Vec<DueToAdd>;
    const KIND: &'static str = "dues";
    const NOUN: &'static str = "dues";
    const MAX_ROWS: usize = DUES_MAX_ROWS;
    const RACED: &'static str = "Someone changed these accounts while this ran. Try again.";

    async fn setup(&self, conn: &mut PgConnection, access: &Access) -> Result<Money, AppError> {
        Ok(money(conn, &access.workspace_id).await?)
    }

    fn parse(
        &self,
        money: &Money,
        raw: &Value,
        index: usize,
        year: i64,
    ) -> Result<Self::Row, RowProblem> {
        due_row(raw, index, &money.currency, year)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        money: &Money,
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let students: HashMap<String, String> =
            students_by_number(conn, &access.workspace_id).await?;
        let existing: Vec<(String, String, i64, String)> = sqlx::query_as(
            "select student_id, name, amount, due_date::text from fee_charge where workspace_id = $1",
        )
        .bind(&access.workspace_id)
        .fetch_all(&mut *conn)
        .await?;
        let plan = plan_dues(&rows, &students, &existing, &money.today);
        Ok(Planned {
            valid: plan.to_add.len(),
            to_create: plan.to_add.len(),
            to_write: plan.to_add.len(),
            already_there: plan.already_there,
            problems: plan.problems,
            data: plan.to_add,
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        dues: &Self::Plan,
    ) -> Result<usize, AppError> {
        let done = sqlx::query(
            "insert into fee_charge (id, workspace_id, student_id, name, amount, due_date)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[],
                                  $4::text[], $5::bigint[], $6::date[])",
        )
        .bind((0..dues.len()).map(|_| Uuid::new_v4().to_string()).collect::<Vec<_>>())
        .bind(&access.workspace_id)
        .bind(dues.iter().map(|d| d.student_id.clone()).collect::<Vec<_>>())
        .bind(dues.iter().map(|d| d.name.clone()).collect::<Vec<_>>())
        .bind(dues.iter().map(|d| d.amount).collect::<Vec<_>>())
        .bind(dues.iter().map(|d| d.due_date.clone()).collect::<Vec<_>>())
        .execute(&mut *conn)
        .await?;
        Ok(usize::try_from(done.rows_affected()).unwrap_or(usize::MAX))
    }

    async fn settle(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        dues: &Self::Plan,
    ) -> Result<(), AppError> {
        let mut students: Vec<String> = dues.iter().map(|d| d.student_id.clone()).collect();
        students.sort();
        students.dedup();
        crate::ledger::charges_changed(conn, access, crate::ledger::Scope::Students(&students))
            .await
    }
}
