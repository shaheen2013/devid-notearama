use actix_web::{http::StatusCode, web};
use chrono::{Duration, NaiveDateTime, Utc};
use sqlx::{Pool, Postgres};
use std::{fmt::Write};
use uuid::Uuid;


use crate::{
  config_env::NOTEARAMA_SALT_STRING, db::model::{Admin, Category, Collection, CollectionNotebookNoteIds, CreateAdmin, NoteUuid, NotearamaNote, NotearamaNotebook, NotebookJoinNoteRow, NotebookSearchResult, NotebookWithNotes, QueryManageAdmins, Sitemap, Submission, SubmissionJoinSubmittedNoteRow, SubmissionWithNotes, SubmittedNote, User}, error::{ClientError, NotearamaWebError}, state::AppState, utilities::auth::{generate_public_id, hash_password}
};


// CONSTANTS //////////////////////////////////////////////////////////////////////////////////////

// This is the value when paging is impemented. 
//const SUBMISSIONS_LIST_FACTOR: i64 = 20;
const SUBMISSIONS_LIST_FACTOR: i64 = 200;

///////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
enum ParamValue {
    Int(i32),
    String(String),
}


#[derive(Debug)]
enum ParamValueUserEdit {
    Int(i32),
    String(String),
    Boolean(bool),
    Uuid(Uuid),
}

// #[derive(Debug, Default)]
// pub struct OffsetSubmissions {
//   pub offset: u64,
//   pub factor: u64,
// }


// ADMINS /////////////////////////////////////////////////////////////////////////////////////////


pub async fn get_admin_by_email(pool: &Pool<Postgres>, email: &str) -> Result<Admin, sqlx::Error> {
  let record = sqlx::query_as!(Admin, "SELECT * FROM admins WHERE email = $1", &email)
    .fetch_one(pool)
    .await?;

  Ok(record)
}


pub async fn get_admin_by_id(pool: &Pool<Postgres>, id: Uuid) -> Result<Admin, NotearamaWebError> {
  let record = sqlx::query_as!(Admin, "SELECT * FROM admins WHERE id = $1", id)
    .fetch_one(pool)
    .await?;

  Ok(record)
}


pub async fn get_admins_for_manage_page(pool: &Pool<Postgres>) -> Result<Vec<QueryManageAdmins>, NotearamaWebError> {
  let records: Vec<QueryManageAdmins> = sqlx::query_as!(QueryManageAdmins, "SELECT id, email, role_id, first_name, last_name, mobile, created_at, updated_at FROM admins;")
    .fetch_all(pool)
    .await?;

  Ok(records)
}

pub async fn query_create_admin(pool: &Pool<Postgres>, admin: &CreateAdmin) -> Result<Uuid, NotearamaWebError> {
  let record = sqlx::query!("INSERT INTO admins (role_id, email, first_name, last_name, phone, mobile, country, state, city) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    &admin.role,
    &admin.email,
    &admin.first_name,
    &admin.last_name,
    &admin.phone,
    &admin.mobile,
    &admin.country,
    &admin.state,
    &admin.city,
  )
  .fetch_one(pool)
  .await?;

  Ok(record.id)    
}

pub async fn delete_admin(pool: &Pool<Postgres>, admin_id: Uuid) -> Result<u64, NotearamaWebError> {
  let query_res = sqlx::query!("DELETE FROM admins WHERE id = $1;", admin_id).execute(pool).await?;
  Ok(query_res.rows_affected())
}


pub async fn update_admin_profile(
    admin: &Admin,
    admin_id: Uuid,
    pool: &Pool<Postgres>,
) -> Result<(), NotearamaWebError> {
    let now: NaiveDateTime = Utc::now().naive_utc();

    let mut query = String::from("UPDATE admins SET ");
    let mut params: Vec<ParamValue> = Vec::new();
    let mut param_count: u8 = 1;

    macro_rules! push_field {
        ($field:expr, $name:expr) => {
            if let Some(val) = &$field {
                query.push_str(&format!("{} = ${}, ", $name, param_count));
                params.push(ParamValue::String(val.clone()));
                param_count += 1;
            }
        };
    }

    if let Some(role_id) = admin.role_id {
        query.push_str(&format!("role_id = ${}, ", param_count));
        params.push(ParamValue::Int(role_id));
        param_count += 1;
    }

    push_field!(admin.email, "email");
    push_field!(admin.first_name, "first_name");
    push_field!(admin.last_name, "last_name");
    push_field!(admin.phone, "phone");
    push_field!(admin.mobile, "mobile");
    push_field!(admin.country, "country");
    push_field!(admin.state, "state");
    push_field!(admin.city, "city");

    if params.is_empty() {
        return Err(NotearamaWebError::Client(ClientError {
            error: "Empty dataset.".to_string(),
            status: StatusCode::BAD_REQUEST.as_u16(),
        }));
    }

    query.push_str(&format!("updated_at = ${}, ", param_count));
    param_count += 1;

    // Strip trailing comma + space
    query.truncate(query.len() - 2);
    query.push_str(&format!(" WHERE id = ${}", param_count));

    let mut query_builder = sqlx::query(&query);

    for param in &params {
        match param {
            ParamValue::String(s) => query_builder = query_builder.bind(s),
            ParamValue::Int(i) => query_builder = query_builder.bind(i),
        }
    }

    query_builder = query_builder.bind(now);
    query_builder = query_builder.bind(admin_id);

    query_builder.execute(pool).await?;

    Ok(())
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// CATEGORIES /////////////////////////////////////////////////////////////////////////////////////

pub async fn get_category(pool: &Pool<Postgres>, id: i32) -> Result<Category, NotearamaWebError> {
  let category: Category = sqlx::query_as!(Category, "SELECT * FROM categories WHERE id = $1", id).fetch_one(pool).await?;

  Ok(category)
}

///////////////////////////////////////////////////////////////////////////////////////////////////


// COLLECTIONS ////////////////////////////////////////////////////////////////////////////////////


pub async fn get_all_ids_to_generate_sitemap_urls_for_collections(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<CollectionNotebookNoteIds>, NotearamaWebError> {
  let rows: Vec<CollectionNotebookNoteIds> = sqlx::query_as!(
      CollectionNotebookNoteIds,
      r#"
      SELECT
          cn.collection_id,
          cn.notebook_id,
          n.id AS note_id
      FROM
          collections c
      JOIN
          collection_notebooks cn ON c.id = cn.collection_id
      JOIN
          notes n ON cn.notebook_id = n.notebook_id
      WHERE
          c.user_id = $1
      "#,
      user_id
  )
  .fetch_all(pool)
  .await?;

  Ok(rows)
}

pub async fn get_all_collections_for_user_by_id(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<Collection>, NotearamaWebError> {
  let collections = sqlx::query_as!(Collection, "SELECT * FROM collections WHERE user_id = $1", user_id)
  .fetch_all(pool)
  .await?;

  Ok(collections)
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTEBOOKS //////////////////////////////////////////////////////////////////////////////////////


pub async fn get_all_user_notebooks_by_user_id(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<NotearamaNotebook>, NotearamaWebError> {
  let notebooks = sqlx::query_as!(NotearamaNotebook, "SELECT * FROM notebooks WHERE user_id = $1;", user_id)
  .fetch_all(pool)
  .await?;

  Ok(notebooks)
}

pub async fn create_notebook_with_notes(state: &web::Data<AppState>, notebook: &NotearamaNotebook, notes: &Vec<NotearamaNote>) -> Result<(), NotearamaWebError> {
  // We shall perform this labyrinthine set of database writes as a transaction to ensure consistency.
  let mut tx= state.pg_pool.begin().await?;

  // Create notebook record.
  let _ = sqlx::query!("INSERT INTO notebooks (id, user_id, category, views, rating, featured, title, notebook_url, total_notes, platform_created_at, platform_updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    notebook.id,
    notebook.user_id,
    notebook.category,
    notebook.views,
    notebook.rating,
    notebook.featured,
    notebook.title,
    notebook.notebook_url,
    notebook.total_notes,
    notebook.platform_created_at,
    notebook.platform_updated_at,
  )
  .execute(&mut *tx)
  .await?;

  let mut current_timestamp = Utc::now().naive_utc();
  // Create note records.
  for note in notes {
    current_timestamp = current_timestamp + Duration::milliseconds(1);
    let _ = sqlx::query!("INSERT INTO notes (id, notebook_id, views, rating, title, content, snippet, css_file_url, css_file_hash, note_url, platform_created_at, platform_updated_at, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
      note.id,
      note.notebook_id,
      note.views,
      note.rating,
      note.title,
      note.content,
      note.snippet,
      note.css_file_url,
      note.css_file_hash,
      note.note_url,
      note.platform_created_at,
      note.platform_updated_at,
      current_timestamp,
      current_timestamp,
    )
    .execute(&mut *tx)
    .await?;
  }

  tx.commit().await?;

  Ok(())
}


pub async fn get_notebook_and_notes_by_notebook_id(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<NotebookWithNotes, NotearamaWebError> {
  let rows: Vec<NotebookJoinNoteRow> = sqlx::query_as!(NotebookJoinNoteRow,
    "SELECT 
    -- notebook fields
    n.id AS notebook_id,
    n.user_id,
    n.category AS category_id,
    n.featured,
    n.views AS notebook_views,
    n.rating AS notebook_rating,
    n.title AS notebook_title,
    n.notebook_url,
    n.total_notes,
    n.platform_created_at AS platform_created_at_notebook,
    n.platform_updated_at AS platform_updated_at_notebook,
    n.created_at AS created_at_notebook,
    n.updated_at AS updated_at_notebook,

    -- note fields
    no.id AS note_id,
    no.notebook_id AS note_notebook_id,
    no.views AS note_views,
    no.rating AS note_rating,
    no.title AS note_title,
    no.content,
    no.snippet,
    no.css_file_url,
    no.css_file_hash,
    no.note_url,
    no.platform_created_at AS platform_created_at_note,
    no.platform_updated_at AS platform_updated_at_note,
    no.created_at,
    no.updated_at

    FROM notebooks n
    JOIN notes no ON no.notebook_id = n.id
    WHERE n.id = $1
    ORDER BY no.created_at ASC",
    notebook_id
  )
  .fetch_all(pool)
  .await?;

  if rows.is_empty() {
    return Err(NotearamaWebError::ActixServer("No rows returned!".to_string()));
  }

  let notebook = NotearamaNotebook {
      id: rows[0].notebook_id,
      user_id: rows[0].user_id,
      category: rows[0].category_id,
      featured: rows[0].featured,
      title: rows[0].notebook_title.clone(),
      notebook_url: rows[0].notebook_url.clone(),
      views: rows[0].notebook_views,
      rating: rows[0].notebook_rating,
      total_notes: rows[0].total_notes,
      platform_created_at: rows[0].platform_created_at_notebook,
      platform_updated_at: rows[0].platform_updated_at_notebook,
      created_at: rows[0].created_at_notebook,
      updated_at: rows[0].updated_at_notebook,
  };

  let notes = rows.into_iter().map(|r| NotearamaNote {
      id: r.note_id,
      notebook_id: r.note_notebook_id,
      views: r.note_views,
      rating: r.note_rating,
      title: r.note_title,
      content: r.content,
      snippet: r.snippet,
      css_file_url: r.css_file_url,
      css_file_hash: r.css_file_hash,
      note_url: r.note_url,
      platform_created_at: r.platform_created_at_note,
      platform_updated_at: r.platform_updated_at_note,
      created_at: r.created_at,
      updated_at: r.updated_at,
  }).collect();

  Ok(NotebookWithNotes { notebook, notes })
}


pub async fn get_submission_and_notes_by_submission_id(pool: &Pool<Postgres>, submission_id: &Uuid) -> Result<SubmissionWithNotes, NotearamaWebError> {
  let rows: Vec<SubmissionJoinSubmittedNoteRow> = sqlx::query_as!(SubmissionJoinSubmittedNoteRow,
    "SELECT 
     s.id AS submission_id,
     s.user_id,
     s.title AS submission_title,
     s.total_notes,
     s.created_at AS submission_created_at,
     s.updated_at AS submission_updated_at,
     s.submitted_at,
     COALESCE(sn.id, '00000000-0000-0000-0000-000000000000'::uuid) AS id,
     COALESCE(sn.notebook_id, s.id) AS notebook_id,
     COALESCE(sn.title, '') AS title,
     COALESCE(sn.content, '') AS content,
     COALESCE(sn.snippet, '') AS snippet,
     COALESCE(sn.css_file_url, '') AS css_file_url,
     COALESCE(sn.css_file_hash, '') AS css_file_hash,
     COALESCE(sn.note_url, '') AS note_url,
     COALESCE(sn.created_at, s.created_at) AS created_at,
     COALESCE(sn.updated_at, s.updated_at) AS updated_at
      FROM submissions s
      LEFT JOIN submitted_notes sn ON sn.notebook_id = s.id
      WHERE s.id = $1
      ORDER BY s.submitted_at ASC",
    submission_id
  )
  .fetch_all(pool)
  .await?;

  if rows.is_empty() {
    return Err(NotearamaWebError::ActixServer("No rows returned!".to_string()));
  }

  let submission = Submission {
      id: rows[0].submission_id,
      user_id: rows[0].user_id,
      title: rows[0].submission_title.clone(),
      total_notes: rows[0].total_notes,
      created_at: rows[0].submission_created_at,
      updated_at: rows[0].submission_updated_at,
      submitted_at: rows[0].submitted_at,
  };

  let notes = rows.into_iter()
    .filter(|r| r.id.is_some())
    .map(|r| SubmittedNote {
      id: r.id,
      notebook_id: r.notebook_id,
      title: r.title,
      content: r.content,
      snippet: r.snippet,
      css_file_url: r.css_file_url,
      css_file_hash: r.css_file_hash,
      note_url: r.note_url,
      created_at: r.created_at,
      updated_at: r.updated_at,
    }).collect();

  Ok(SubmissionWithNotes { submission, notes })
}


pub async fn flip_featured(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<(), NotearamaWebError> {
  let _  = sqlx::query!("UPDATE notebooks
    SET featured = NOT featured
    WHERE id = $1;",
  notebook_id)
  .execute(pool)
  .await?;

  Ok(())
}

pub async fn delete_notebook(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<Uuid, NotearamaWebError> {
  let record = sqlx::query!("DELETE FROM notebooks WHERE id = $1 RETURNING user_id;", notebook_id)
  .fetch_one(pool)
  .await?;

  Ok(record.user_id)
}


pub async fn update_notebook_category_query(pool: &Pool<Postgres>, category_id: i32, notebook_id: &Uuid) -> Result<(), NotearamaWebError> {
  let _record = sqlx::query!("UPDATE notebooks SET category = $1 WHERE id = $2", category_id, notebook_id)
  .execute(pool)
  .await?;

  Ok(())
}


pub async fn query_notebooks_by_title(pool: &Pool<Postgres>, input: &str) -> Result<Vec<NotebookSearchResult>, NotearamaWebError> {
  let like_pattern = format!("%{}%", input); 
  // let records: Vec<NotearamaNotebook> = sqlx::query_as!(
  //   NotearamaNotebook,
  //   "SELECT * FROM notebooks WHERE LOWER(title) LIKE LOWER($1) ORDER BY created_at;",
  //   like_pattern,
  // ).fetch_all(pool).await?;


    let records: Vec<NotebookSearchResult> = sqlx::query_as!(
        NotebookSearchResult,
        r#"
        SELECT
          n.id AS notebook_id,
          n.title AS notebook_title,
          n.category AS notebook_category,
          n.featured AS notebook_featured,
          u.username AS user_username,
          (
            SELECT no.id
            FROM notes no
            WHERE no.notebook_id = n.id
            ORDER BY no.created_at
            LIMIT 1
          ) AS first_note_id
        FROM notebooks n
        JOIN users u ON u.id = n.user_id
        WHERE n.title ILIKE $1
        ORDER BY n.created_at;
        "#,
        like_pattern
    )
    .fetch_all(pool)
    .await?;


  Ok(records)
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// NOTES //////////////////////////////////////////////////////////////////////////////////////////


pub async fn get_all_user_notes_by_user_id(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Vec<NotearamaNote>, NotearamaWebError> {
    let notes = sqlx::query_as!(
        NotearamaNote,
        r#"
        SELECT
            n.id,
            n.notebook_id,
            n.views,
            n.rating,
            n.title,
            n.content,
            n.snippet,
            n.css_file_url,
            n.css_file_hash,
            n.note_url,
            n.platform_created_at,
            n.platform_updated_at,
            n.created_at,
            n.updated_at
        FROM
            notes n
        INNER JOIN
            notebooks nb ON n.notebook_id = nb.id
        WHERE
            nb.user_id = $1
        "#,
        user_id
    )
    .fetch_all(pool)
    .await?;

    Ok(notes)
}


pub async fn get_first_notebook_id_for_notebook(pool: &Pool<Postgres>, notebook_id: &Uuid) -> Result<Uuid, NotearamaWebError> {
  let note: NoteUuid = sqlx::query_as!(NoteUuid, "SELECT id FROM notes WHERE notebook_id = $1 ORDER BY created_at", notebook_id)
  .fetch_one(pool)
  .await?;

  Ok(note.id)
}




///////////////////////////////////////////////////////////////////////////////////////////////////


// SITEMAPS ///////////////////////////////////////////////////////////////////////////////////////

pub async fn get_sitemap_by_user(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<Sitemap, NotearamaWebError> {
  let sitemap: Sitemap = sqlx::query_as!(Sitemap, "SELECT * FROM sitemaps WHERE user_id = $1", user_id)
  .fetch_one(pool)
  .await?;

  Ok(sitemap)
}

pub async fn get_all_user_sitemaps(pool: &Pool<Postgres>) -> Result<Vec<String>, NotearamaWebError> {
  let raw_results: Vec<Option<String>> = sqlx::query_scalar!(
      r#"
      SELECT sitemap FROM users WHERE sitemap IS NOT NULL
      "#
  )
  .fetch_all(pool)
  .await?;

  let results: Vec<String> = raw_results.into_iter().filter_map(|s| s).collect();
  Ok(results)
}

pub async fn create_or_update_user_sitemap_entry(pool: &Pool<Postgres>, sm: &Sitemap) -> Result<(), NotearamaWebError> {
  sqlx::query!(
      r#"
      INSERT INTO sitemaps (user_id, sitemap, last_updated)
      VALUES ($1, $2, $3)
      ON CONFLICT (user_id) DO UPDATE
      SET sitemap = EXCLUDED.sitemap,
          last_updated = EXCLUDED.last_updated
      "#,
      sm.user_id,
      sm.sitemap,
      sm.last_updated
  )
  .execute(pool)
  .await?;

  Ok(())
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SITEMAPINDEX ///////////////////////////////////////////////////////////////////////////////////


pub async fn update_sitemapindex(pool: &Pool<Postgres>, sitemapindex: &str) -> Result<(), NotearamaWebError> {
  let _ = sqlx::query!("UPDATE sitemapindex SET index_xml = $1 WHERE id = TRUE", sitemapindex)
  .execute(pool)
  .await?;

  Ok(())
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// SUBMISSIONS ////////////////////////////////////////////////////////////////////////////////////


pub async fn get_submission(pool: &Pool<Postgres>, id: &Uuid) -> Result<Submission, NotearamaWebError> {
  let submission: Submission = sqlx::query_as!(Submission, "SELECT * FROM submissions WHERE id = $1",
    id,
  )
  .fetch_one(pool)
  .await?;

  Ok(submission)
}


pub async fn get_submissions_by_offset(pool: &Pool<Postgres>, offset: i64) -> Result<Vec<Submission>, NotearamaWebError> {
  let next_db_offset: i64 = SUBMISSIONS_LIST_FACTOR * offset;

  let submissions: Vec<Submission> = sqlx::query_as!(Submission, "SELECT * FROM submissions OFFSET $1 LIMIT $2",
    next_db_offset,
    SUBMISSIONS_LIST_FACTOR,
  )
  .fetch_all(pool)
  .await?;

  Ok(submissions)
}

pub async fn get_submission_notes(pool: &Pool<Postgres>, id: &Uuid) -> Result<Vec<SubmittedNote>, NotearamaWebError> {
  let notes: Vec<SubmittedNote> = sqlx::query_as!(SubmittedNote, "SELECT * FROM submitted_notes WHERE notebook_id = $1", id)
  .fetch_all(pool)
  .await?;

  Ok(notes)
}

pub async fn delete_submission(pool: &Pool<Postgres>, id: &Uuid) -> Result<(), NotearamaWebError> {
  sqlx::query!("DELETE FROM submissions WHERE id = $1;", id).execute(pool).await?;

  Ok(())
}



///////////////////////////////////////////////////////////////////////////////////////////////////




// USERS //////////////////////////////////////////////////////////////////////////////////////////


pub async fn get_user_by_email(pool: &Pool<Postgres>, email: &str) -> Result<User, sqlx::Error> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE email = $1", &email)
    .fetch_one(pool)
    .await?;

  Ok(record)
}


pub async fn get_user_by_id(pool: &Pool<Postgres>, id: &Uuid) -> Result<User, NotearamaWebError> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
    .fetch_one(pool)
    .await?;

  Ok(record)
}

pub async fn get_user_by_username(pool: &Pool<Postgres>, username: &str) -> Result<User, NotearamaWebError> {
  let record = sqlx::query_as!(User, "SELECT * FROM users WHERE username = $1", username)
    .fetch_one(pool)
    .await?;

  Ok(record)
}

pub async fn query_create_user(pool: &Pool<Postgres>, new_user: &mut User) -> Result<(), NotearamaWebError> {
  let uuid: Uuid = Uuid::new_v4();

  // Create a username
  let username: String = generate_public_id(&uuid, &(*NOTEARAMA_SALT_STRING));
  // new_user.username = Some(username);

  if let Some(pass) = &new_user.password {
    new_user.password = Some(hash_password(pass.clone())?);
  }

  let _record = sqlx::query!("INSERT INTO users (id, username, role_id, sitemap, email_verified, email, password, first_name, last_name, phone, mobile, country, state, city) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) RETURNING id", 
    uuid,
    username,
    new_user.role_id,
    new_user.sitemap,
    new_user.email_verified,
    new_user.email,
    new_user.password,
    new_user.first_name,
    new_user.last_name,
    new_user.phone,
    new_user.mobile,
    new_user.country,
    new_user.state,
    new_user.city,
  )
  .fetch_one(pool).await?;

  Ok(())
}


pub async fn query_users_by_email(pool: &Pool<Postgres>, input: &str) -> Result<Vec<User>, NotearamaWebError> {
  let like_pattern = format!("%{}%", input); 
  let records: Vec<User> = sqlx::query_as!(
    User,
    "SELECT * FROM users WHERE email LIKE $1 ORDER BY email LIMIT 10",
    like_pattern,
  ).fetch_all(pool).await?;

  Ok(records)
}

pub async fn delete_user(pool: &Pool<Postgres>, user_id: &Uuid) -> Result<u64, NotearamaWebError> {
  let query_res = sqlx::query!("DELETE FROM users WHERE id = $1;", user_id).execute(pool).await?;
  Ok(query_res.rows_affected())
}

pub async fn update_user_profile(
    user: &User,
    user_id: Uuid,
    pool: &Pool<Postgres>,
) -> Result<(), NotearamaWebError> {
    let now: NaiveDateTime = Utc::now().naive_utc();

    let mut query = String::from("UPDATE users SET ");
    let mut params: Vec<ParamValueUserEdit> = Vec::new();
    let mut param_count: u8 = 1;

    macro_rules! push_field {
        ($field:expr, $name:expr) => {
            if let Some(val) = &$field {
                query.push_str(&format!("{} = ${}, ", $name, param_count));
                params.push(ParamValueUserEdit::String(val.clone()));
                param_count += 1;
            }
        };
    }

    if let Some(role_id) = user.role_id {
        query.push_str(&format!("role_id = ${}, ", param_count));
        params.push(ParamValueUserEdit::Int(role_id));
        param_count += 1;
    }

    if let Some(email_verified) = user.email_verified {
        query.push_str(&format!("email_verified = ${}, ", param_count));
        params.push(ParamValueUserEdit::Boolean(email_verified));
        param_count += 1;
    }

    push_field!(user.email, "email");
    push_field!(user.first_name, "first_name");
    push_field!(user.last_name, "last_name");
    push_field!(user.phone, "phone");
    push_field!(user.mobile, "mobile");
    push_field!(user.country, "country");
    push_field!(user.state, "state");
    push_field!(user.city, "city");

    if params.is_empty() {
        return Err(NotearamaWebError::Client(ClientError {
            error: "Empty dataset.".to_string(),
            status: StatusCode::BAD_REQUEST.as_u16(),
        }));
    }

    query.push_str(&format!("updated_at = ${}, ", param_count));
    param_count += 1;

    // Strip trailing comma + space
    query.truncate(query.len() - 2);
    query.push_str(&format!(" WHERE id = ${}", param_count));

    let mut query_builder = sqlx::query(&query);

    for param in &params {
        match param {
            ParamValueUserEdit::String(s) => query_builder = query_builder.bind(s),
            ParamValueUserEdit::Int(i) => query_builder = query_builder.bind(i),
            ParamValueUserEdit::Boolean(b) => query_builder = query_builder.bind(b),
            ParamValueUserEdit::Uuid(u) => query_builder = query_builder.bind(u),
        }
    }

    query_builder = query_builder.bind(now);
    query_builder = query_builder.bind(user_id);

    query_builder.execute(pool).await?;

    Ok(())
}

// UPDATE users SET role = $1 WHERE id = $2 AND role IS DISTINCT FROM $1;

pub async fn update_user_role(pool: &Pool<Postgres>, user_id: &Uuid, role: i32) -> Result<(), NotearamaWebError> {
  sqlx::query!("UPDATE users SET role_id = $1, updated_at = NOW() WHERE id = $2 AND role_id IS DISTINCT FROM $1", role, user_id).execute(pool).await?;

  Ok(())
}

pub async fn update_sitemap_on_user(pool: &Pool<Postgres>, user_id: &Uuid, sitemap: &str) -> Result<(), NotearamaWebError> {
  sqlx::query!("UPDATE users SET sitemap = $1, updated_at = NOW() WHERE id = $2", sitemap, user_id).execute(pool).await?;
  Ok(())
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// HELPERS ////////////////////////////////////////////////////////////////////////////////////////

pub fn generate_sitemapindex(sitemaps: &Vec<String>) -> Result<String, NotearamaWebError> {
  // We'll do 512 bytes for the curated.xml entry and for wrapper. 400 bytes for each additional entry.
  let bytes_to_allocate: usize = 512 + 400 * sitemaps.len();

  let mut output: String = String::with_capacity(bytes_to_allocate);
  // XML preamble
  write!(
      output,
      r#"<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <sitemap>
    <loc>https://app.notearama.com/sitemaps/curated.xml</loc>
    <lastmod>2025-07-12</lastmod>
  </sitemap>
"#
  )?;

  for user_sitemap in sitemaps {
    write!(
      output,
      "  {}\n",
      user_sitemap
    )?;
  }

  output.push_str("</sitemapindex>\n");

  Ok(output)
}


///////////////////////////////////////////////////////////////////////////////////////////////////