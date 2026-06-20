use actix_web::{get, post, put, error::ResponseError, web::Path, web::Json, web::Data, HttpResponse, http::{header::ContentType, StatusCode}, Responder};

use serde::{Serialize, Deserialize};
use strum_macros::Display;
use crate::model::task::Task;
use crate::model::task::TaskState;
use crate::repository::db::DDBRepository;

#[derive(Deserialize, Serialize)]
pub struct TaskIdentifier {
    task_global_id: String,

}

#[derive(Deserialize)]
pub struct TaskCompletionRequest {
    result_file: String
}

#[derive(Deserialize)]
pub struct SubmitTaskRequest {
    user_id: String,
    task_type: String,
    source_file: String,
}
#[derive(Debug, Display)]
pub enum TaskError {
    TaskNotFound,
    TaskUpdateFailure,
    TaskCreationFailure,
    BadTaskRequest
}

impl ResponseError for TaskError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .insert_header(ContentType::json())
            .body(self.to_string())
    }

    fn status_code(&self) -> StatusCode {
        match self {
            TaskError::TaskNotFound => StatusCode::NOT_FOUND,
            TaskError::BadTaskRequest => StatusCode::BAD_REQUEST,
            TaskError::TaskCreationFailure => StatusCode::FAILED_DEPENDENCY,
            TaskError::TaskUpdateFailure => StatusCode::FAILED_DEPENDENCY
        }
    }
}

#[get("/tasks")]
pub async fn get_tasks(ddb_repo: Data<DDBRepository>) -> impl Responder {
    let task = ddb_repo.get_all().await;

    match task {
        Some(task_) => HttpResponse::Ok().body(format!("{:?}", task_)),
        None => HttpResponse::NotFound().body("task not found")
    }
}

#[get("/task/{task_global_id}")]
pub async fn get_task(task_identifier: Path<TaskIdentifier>, ddb_repo: Data<DDBRepository>) -> Result<Json<Task>,TaskError> {
    let task = ddb_repo.get_task(
        task_identifier.into_inner().task_global_id
    ).await;

    match task {
        Some(task) => Ok(Json(task)),
        None => Err(TaskError::TaskNotFound)
    }
}

async fn state_transition ( //TODO this doesnt work
    ddb_repo: Data<DDBRepository>,
    task_global_id: String,
    new_state: TaskState,
    result_file: Option<String>
) -> Result<Json<TaskIdentifier>, TaskError> {
    let mut task = match ddb_repo.get_task(
        task_global_id
    ).await {
        Some(task) => task,
        None => return Err(TaskError::TaskNotFound)
    };
    if !task.can_transition_to(&new_state) {
        return Err(TaskError::BadTaskRequest);
    }
    task.state = new_state;
    task.result_file = result_file;

    let task_identifier = task.get_global_id();
    match ddb_repo.put_task(task).await {
        Some(_task) => Ok(Json(TaskIdentifier {task_global_id: task_identifier})), //TODO finish porting
        None => Err(TaskError::TaskUpdateFailure)

    }
}

#[put("/task/{task_global_id}/start")]
pub async fn start_task(
    ddb_repo: Data<DDBRepository>,
    task_identifier: Path<TaskIdentifier>
) -> Result<Json<TaskIdentifier>, TaskError> {
    state_transition(
        ddb_repo,
        task_identifier.into_inner().task_global_id,
        TaskState::InProgress,
        None
    ).await
}

#[put("/task/{task_global_id}/complete")]
pub async fn complete(
    ddb_repo: Data<DDBRepository>,
    task_identifier: Path<TaskIdentifier>,
    completion_request: Json<TaskCompletionRequest>
) -> Result<Json<TaskIdentifier>, TaskError> {
    state_transition(
        ddb_repo,
        task_identifier.into_inner().task_global_id,
        TaskState::Completed,
        Some(completion_request.result_file.clone())
    ).await
}

#[post("/task")]
pub async fn submit_task(
    ddb_repo: Data<DDBRepository>,
    request: Json<SubmitTaskRequest>
) -> Result<Json<TaskIdentifier>, TaskError> {
    let task = Task::new(
        request.user_id.clone(),
        request.task_type.clone(),
        request.source_file.clone()
    );
    match ddb_repo.put_task(task).await {
        Some(task_part) => Ok(Json(TaskIdentifier{task_global_id: task_part.task_uuid.clone()})),
        None => Err(TaskError::TaskCreationFailure)
    }
}
