use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub value: i64,
    pub timeout_ms: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BatchReport {
    pub processed: usize,
    pub total: i64,
    pub results: Vec<JobResult>,
    pub errors: Vec<(String, WorkerError)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOutcome {
    pub id: String,
    pub result: Result<JobResult, WorkerError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub id: String,
    pub output: i64,
}

#[derive(Debug, Error, Clone, Serialize, Deserialize)]
pub enum WorkerError {
    #[error("invalid job data: {0}")]
    InvalidJob(String),

    #[error("job processing failed: {0}")]
    ProcessingError(String),

    #[error("timeout: {0}")]
    Timeout(String),

    #[error("cancelled")]
    Cancelled,

    #[error("io error: {0}")]
    IoError(String),
}
