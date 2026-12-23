use enums::tauri::tasks::task_failure_type::TaskFailureType;
use crate::connection::TaskDbConnection;
use crate::error::SqliteTasksError;
use enums::tauri::tasks::task_status::TaskStatus;
use tokens::tokens::sqlite::tasks::TaskId;

pub struct UpdateTaskWithRichFailureArgs<'a> {
  pub db: &'a TaskDbConnection,
  pub task_id: &'a TaskId,
  pub status: TaskStatus,
  pub maybe_failure_type: Option<TaskFailureType>,
  pub maybe_failure_message: Option<&'a str>,
}

/// Returns true if rows were updated.
pub async fn update_task_status_with_rich_failure(
  args: UpdateTaskWithRichFailureArgs<'_>,
) -> Result<bool, SqliteTasksError> {

  // TODO(bt,2025-07-12): Fix this. The sqlx mysql queries never required temporaries
  let task_id_temp = args.task_id.as_str();
  let status_temp = args.status.to_str();
  let maybe_failure_type_temp = args.maybe_failure_type.map(|val| val.to_str());

  // Trim the message so it doesn't overflow the database column.
  // Cut on a char boundary: the message is untrusted provider text, so
  // byte 255 can fall inside a multi-byte character.
  let maybe_failure_message_temp = args.maybe_failure_message
      .map(|s| truncate_on_char_boundary(s, 255));

  // info!("Update task id: {}, status: {}", task_id_temp, status_temp);

  // TODO(bt,2025-07-15): We can't set a LIMIT without a certain compiler flag for SQLite ?
  let query = sqlx::query!(r#"
    UPDATE tasks
    SET task_status = ?,
    on_failure_type = ?,
    on_failure_message = ?
    WHERE id = ?
  "#,
      status_temp,
      maybe_failure_type_temp,
      maybe_failure_message_temp,
      task_id_temp,
  );

  // info!("query: {:?}", query.sql());

  let res = query.execute(args.db.get_pool()).await?;
  let rows_updated = res.rows_affected() > 0;

  Ok(rows_updated)
}

fn truncate_on_char_boundary(s: &str, max_len: usize) -> &str {
  if s.len() <= max_len {
    return s;
  }
  let mut end = max_len;
  while !s.is_char_boundary(end) {
    end -= 1;
  }
  &s[..end]
}

#[cfg(test)]
mod tests {
  use super::truncate_on_char_boundary;

  #[test]
  fn returns_short_strings_unchanged() {
    assert_eq!(truncate_on_char_boundary("ok", 255), "ok");
    assert_eq!(truncate_on_char_boundary(&"a".repeat(255), 255).len(), 255);
  }

  #[test]
  fn truncates_ascii_to_max_len() {
    assert_eq!(truncate_on_char_boundary(&"a".repeat(300), 255).len(), 255);
  }

  #[test]
  fn does_not_split_a_multi_byte_character_at_the_cut() {
    // 255 is not divisible by 3, so `&s[..255]` lands inside a CJK char.
    let s = "界".repeat(100);
    let truncated = truncate_on_char_boundary(&s, 255);
    assert!(truncated.len() <= 255);
    assert!(truncated.chars().all(|c| c == '界'));
    // 85 chars fit in 255 bytes; the 86th would need 258.
    assert_eq!(truncated.chars().count(), 85);
  }

  #[test]
  fn keeps_an_emoji_straddling_the_cut_intact() {
    let s = format!("{}{}", "a".repeat(254), "😀");
    let truncated = truncate_on_char_boundary(&s, 255);
    assert_eq!(truncated, "a".repeat(254));
  }
}
