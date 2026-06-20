//my take on porting ddb.rs from aws_sdk_dynamodb to surrealdb
use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::opt::auth::Root;
use surrealdb::{Error, Surreal};
use crate::model::task::Task;

#[derive(Clone)]
pub struct DDBRepository {
    pub client: Surreal<Client>,
    pub name_space: String,
    pub db_name: String,
}

impl DDBRepository {
    pub async fn init() -> Result<Self, Error> {
        let client = Surreal::new::<Ws>("127.0.0.1:8000").await?;
        client.signin(Root {
            username: "root",
            password: "root"
        }).await?;
        client.use_ns("surreal").use_db("task").await.unwrap();
        Ok(DDBRepository {
            client,
            name_space: String::from("surreal"),
            db_name: String::from("task"),
        })
    }

    pub async fn get_all(&self) -> Option<Vec<Task>> {
        let tasks = self.client.select("task").await;
        match tasks {
            Ok(all_tasks) => Some(all_tasks),
            Err(_) => None,
        }
    }

    pub async fn put_task(&self, task: Task) -> Option<Task> {
        let result = self
            .client
            .create(("task", task.task_uuid.clone()))
            .content(task)
            .await;
        match result {
            Ok(try_res) => match try_res {
                Some(task) => Some(task),
                None => None
            }
            Err(_) => None
        }
    }

    pub async fn get_task(&self, task_uuid: String) -> Option<Task> {
        let result = self
            .client
            .select(("task", task_uuid.clone()))
            .await;
        match result {
            Ok(try_res) => match try_res {
                Some(task) => Some(task),
                None => None
            }
            Err(_) => None
        }
    }
}