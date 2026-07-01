//! warden-orchestrator — durable job/flow FSM over an ACID PULL-queue.  No broker.
//!
//! PORT FROM: windmill  (ALREADY RUST — adapt, don't translate)
//!   - backend/windmill-common/src/worker.rs:550   `... FOR UPDATE SKIP LOCKED` — the whole queue
//!   - backend/windmill-queue/src/jobs.rs:3763      `pull()` FIFO+priority pull loop (50ms, no Redis)
//!   - backend/windmill-queue/src/jobs.rs:3983      `pull_single_job_..no_concurrency_limit` mark-running
//!   - backend/windmill-queue/src/flow_status.rs:9  `update_flow_status_in_progress` JSONB `jsonb_set` FSM
//!   - backend/windmill-worker/src/worker.rs:739    `JobIsolationLevel` {None|Unshare|Nsjail} per-job sandbox
//! CORPUS VERDICT (../../analysis/windmill.md §3 T5): windmill ships isolation OFF by default
//!   (DISABLE_NSJAIL=true, unshare-PID only). We invert it — sandbox is a REQUIRED tick precondition,
//!   and every gated ActionKind passes warden-policy before a Job ever enters `queued`.
#![allow(dead_code, unused)]

use warden_core::{ActionRequest, Result, SessionId};

/// A queue row. Durable, idempotent, ACID per-job — the single source of truth.
pub struct Job {
    pub session: SessionId,
    pub kind_json: String,     // serialized warden_core::ActionKind (the gated payload)
    pub flow: FlowState,       // JSONB blob: the FSM lives IN the row (windmill v2_job_status)
    pub priority: i16,         // higher wins within a tag; ties broke FIFO by enqueue time
    pub isolation: Isolation,  // per-job sandbox tier — a tick PRECONDITION, never opt-in
}

pub struct JobId(pub String);

/// Per-job sandbox tier. PORT: worker.rs:739 JobIsolationLevel — but `None` is a HARD ERROR here,
/// not a silent default (windmill's T5 footgun). Warded execution starts at Unshare.
pub enum Isolation { Unshare, Nsjail }

/// The flow FSM, stored as one JSONB blob per job and stepped via `jsonb_set`.
/// PORT: flow_status.rs — Waiting -> InProgress -> {Completed|Failed}; replay = re-read + resume-at-step.
pub enum FlowState {
    Waiting,
    InProgress { step: u32, running: JobId },
    Completed,
    Failed { step: u32, reason: String },
}

/// The one contract the hub drives on a timer. Each `tick` claims AT MOST one job under
/// `FOR UPDATE SKIP LOCKED`, so N daemons pull the same table with zero coordination.
pub trait Orchestrator: Send + Sync {
    fn enqueue(&self, job: Job) -> Result<JobId>;
    fn tick(&self) -> Result<()>;
}

/// Postgres/SQLite-backed pull-queue. Same schema, two backends behind one trait.
pub struct PgQueue {
    // pool · WORKER_PULL_QUERIES (per-tag) · sleep_ms · worker_name ... (expand)
}

impl Orchestrator for PgQueue {
    fn enqueue(&self, _job: Job) -> Result<JobId> {
        // PORT: INSERT into `queued_job` in one txn; policy-gated payload only (warden-policy
        // ran at the call site — a Denied ActionKind never reaches this row).
        todo!("insert queued_job row, return JobId")
    }
    fn tick(&self) -> Result<()> {
        // PORT: jobs.rs:3763 pull -> worker.rs:550 `FOR UPDATE SKIP LOCKED LIMIT 1`
        //       -> jobs.rs:3983 atomically flip running=true (mark-as-running)
        //       -> advance FlowState via flow_status.rs jsonb_set
        //       -> hand the Job to warden-sandbox at its Isolation tier (cross-spoke: at the hub).
        //       On panic/crash the row stays `queued` (lock released) => at-least-once, replayable.
        todo!("SKIP LOCKED pull -> mark running -> step FSM -> dispatch under sandbox")
    }
}

/// Step a job's flow one transition, in the SAME txn that marked it running (windmill's atomicity).
/// PORT: flow_status.rs:9 update_flow_status_in_progress — the ONLY writer of FlowState.
pub trait FlowStepper: Send + Sync {
    fn advance(&self, job: &JobId, from: FlowState) -> Result<FlowState>;
}
