use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use crate::model::{BatchReport, Job, JobOutcome};
use crate::worker::process_job;

pub fn run(jobs: Vec<Job>, workers: usize) -> BatchReport {
    let (job_tx, job_rx) = mpsc::channel::<Job>();

    // Receiver is wrapped in Arc<Mutex<_>> because std::mpsc::Receiver
    // is single-consumer; this allows multiple worker threads to pull jobs safely.
    let job_rx = Arc::new(Mutex::new(job_rx));

    let (res_tx, res_rx) = mpsc::channel::<JobOutcome>();

    for _ in 0..workers {
        let job_rx = Arc::clone(&job_rx);
        let res_tx = res_tx.clone();
        thread::spawn(move || loop {
            let job = {
                let rx = job_rx.lock().unwrap();
                rx.recv()
            };

            match job {
                Ok(job) => {
                    let id = job.id.clone();
                    let result = process_job(job);
                    let outcome = JobOutcome { id, result };
                    let _ = res_tx.send(outcome);
                }
                Err(_) => break,
            }
        });
    }

    for job in jobs {
        job_tx.send(job).unwrap();
    }

    drop(job_tx);

    // Drop the original result sender so that the result channel
    // closes once all worker threads exit; otherwise the receiver
    // would block forever waiting for more messages.
    drop(res_tx);

    let mut results = Vec::new();
    let mut errors = Vec::new();

    for outcome in res_rx {
        match outcome.result {
            Ok(job_result) => results.push(job_result),
            Err(err) => errors.push((outcome.id, err)),
        }
    }

    results.sort_by(|a, b| a.id.cmp(&b.id));
    errors.sort_unstable_by(|a, b| a.0.cmp(&b.0));

    let processed = results.len() + errors.len();
    let total: i64 = results.iter().map(|r| r.output).sum();

    BatchReport {
        processed,
        total,
        results,
        errors,
    }
}
