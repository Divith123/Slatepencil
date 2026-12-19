//! Classes and their sections from spreadsheet rows.

use domain_operations::bulk::RowProblem;
use std::future::Future;

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::bulk::{
    engine::run::{Importer, Planned},
    school::class_rows::{
        CLASSES_MAX_ROWS, ClassPlan, ParsedClassRow, StoredClass, class_row, merge_classes,
        plan_classes,
    },
};
use crate::{error::AppError, extract::access::Access};

/// What the write needs: the plan and where the next class goes in the list.
pub(in crate::bulk) struct ClassData {
    /// The classes and sections to add.
    pub plan: ClassPlan,
    next_position: i32,
}

/// Classes and their sections. A class the institution lacks is added; one it has gets only the
/// sections it lacks; whatever is already there is left exactly as it is.
pub(in crate::bulk) struct Classes;

fn count(done: &sqlx::postgres::PgQueryResult) -> usize {
    usize::try_from(done.rows_affected()).unwrap_or(usize::MAX)
}

impl Importer for Classes {
    type Setup = ();
    type Row = ParsedClassRow;
    type Plan = ClassData;
    const KIND: &'static str = "classes";
    const NOUN: &'static str = "classes";
    const MAX_ROWS: usize = CLASSES_MAX_ROWS;
    const RACED: &'static str =
        "Someone added one of these {group.many} while this ran. Try again.";

    fn setup(
        &self,
        _: &mut PgConnection,
        _: &Access,
    ) -> impl Future<Output = Result<(), AppError>> + Send {
        std::future::ready(Ok(()))
    }

    fn parse(&self, (): &(), raw: &Value, index: usize, _: i64) -> Result<Self::Row, RowProblem> {
        class_row(raw, index)
    }

    async fn plan(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        (): &(),
        rows: Vec<Self::Row>,
    ) -> Result<Planned<Self::Plan>, AppError> {
        let classes: Vec<(String, String, i32)> =
            sqlx::query_as("select id, name, position from school_class where workspace_id = $1")
                .bind(&access.workspace_id)
                .fetch_all(&mut *conn)
                .await?;
        let sections: Vec<(String, String)> = sqlx::query_as(
            "select s.class_id, s.name from class_section s
               join school_class c on c.id = s.class_id where c.workspace_id = $1",
        )
        .bind(&access.workspace_id)
        .fetch_all(&mut *conn)
        .await?;
        let next_position = classes.iter().map(|c| c.2).max().map_or(0, |p| p + 1);
        let have: Vec<StoredClass> = classes
            .into_iter()
            .map(|(id, name, position)| StoredClass {
                sections: sections
                    .iter()
                    .filter(|(class_id, _)| *class_id == id)
                    .map(|(_, n)| n.clone())
                    .collect(),
                id,
                name,
                position,
            })
            .collect();
        let plan = plan_classes(&merge_classes(rows), &have);
        let of_new: usize = plan.new_classes.iter().map(|c| c.sections.len()).sum();
        let mut touched: Vec<&str> = plan
            .new_sections
            .iter()
            .map(|s| s.class_id.as_str())
            .collect();
        touched.sort_unstable();
        touched.dedup();
        Ok(Planned {
            valid: plan.new_classes.len() + touched.len(),
            to_create: plan.new_classes.len() + plan.new_sections.len(),
            to_write: plan.new_classes.len() + of_new + plan.new_sections.len(),
            already_there: plan.already_there,
            problems: plan.problems.clone(),
            data: ClassData {
                plan,
                next_position,
            },
        })
    }

    async fn write(
        &self,
        conn: &mut PgConnection,
        access: &Access,
        data: &Self::Plan,
    ) -> Result<usize, AppError> {
        let plan = &data.plan;
        let class_ids: Vec<String> = plan
            .new_classes
            .iter()
            .map(|_| Uuid::new_v4().to_string())
            .collect();
        let positions: Vec<i32> = (data.next_position..).take(class_ids.len()).collect();
        let classes = sqlx::query(
            "insert into school_class (id, workspace_id, name, stage, position)
             select * from unnest($1::text[], array_fill($2::text, array[cardinality($1)]), $3::text[], $4::text[], $5::int[])",
        )
        .bind(&class_ids)
        .bind(&access.workspace_id)
        .bind(plan.new_classes.iter().map(|c| c.name.clone()).collect::<Vec<_>>())
        .bind(plan.new_classes.iter().map(|c| c.stage.map(str::to_owned)).collect::<Vec<_>>())
        .bind(&positions)
        .execute(&mut *conn)
        .await?;
        let mut owners = Vec::new();
        let mut names = Vec::new();
        let mut places: Vec<Option<i32>> = Vec::new();
        let capacity = |c: Option<i64>| c.and_then(|n| i32::try_from(n).ok());
        for (id, class) in class_ids.iter().zip(&plan.new_classes) {
            for section in &class.sections {
                owners.push(id.clone());
                names.push(section.name.clone());
                places.push(capacity(section.capacity));
            }
        }
        for section in &plan.new_sections {
            owners.push(section.class_id.clone());
            names.push(section.name.clone());
            places.push(capacity(section.capacity));
        }
        let sections = sqlx::query(
            "insert into class_section (id, class_id, name, capacity)
             select gen_random_uuid()::text, * from unnest($1::text[], $2::text[], $3::int[])",
        )
        .bind(&owners)
        .bind(&names)
        .bind(&places)
        .execute(&mut *conn)
        .await?;
        Ok(count(&classes) + count(&sections))
    }
}
