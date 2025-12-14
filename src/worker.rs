use crate::model::WorkerError;
use crate::model::{Job, JobResult};
use std::time::{Duration, Instant};

pub fn process_job(job: Job) -> Result<JobResult, WorkerError> {
    if job.id.trim().is_empty() {
        return Err(WorkerError::InvalidJob("job id is empty".into()));
    }
    let start = Instant::now();
    let timeout = Duration::from_millis(job.timeout_ms);

    let mut acc = job.value;

    // Cooperative per-job timeout: the job periodically checks
    // whether it has exceeded its allowed execution time and
    // aborts early without affecting other workers.
    for _ in 0..5_000_000 {
        if start.elapsed() > timeout {
            return Err(WorkerError::Timeout(format!(
                "job {} exceeded {} ms",
                job.id, job.timeout_ms
            )));
        }
        acc = acc.wrapping_add(1);
    }

    let output = acc
        .checked_mul(2)
        .ok_or_else(|| WorkerError::ProcessingError("integer overflow".into()))?;

    Ok(JobResult { id: job.id, output })
}
