mod model;
mod processor;
mod worker;

use crate::model::Job;

fn main() {
    let jobs = vec![
        Job {
            id: "a".into(),
            value: 10,
            timeout_ms: 200,
        },
        Job {
            id: "b".into(),
            value: 20,
            timeout_ms: 200,
        },
        Job {
            id: "c".into(),
            value: -5,
            timeout_ms: 200,
        },
    ];

    let workers = 4;
    let report = processor::run(jobs, workers);

    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
