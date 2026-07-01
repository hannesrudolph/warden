//! Durable job orchestration interfaces.
//!
//! The database pull queue is not implemented. Jobs keep a typed `ActionKind`
//! rather than caller-provided JSON so invalid payloads cannot enter the queue
//! through this API.

use warden_core::{ActionKind, Error, Result, SessionId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub session: SessionId,
    pub action: ActionKind,
    pub flow: FlowState,
    pub priority: i16,
    pub isolation: Isolation,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct JobId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    Unshare,
    Nsjail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowState {
    Waiting,
    InProgress { step: u32, running: JobId },
    Completed,
    Failed { step: u32, reason: String },
}

pub trait Orchestrator: Send + Sync {
    fn enqueue(&self, job: Job) -> Result<JobId>;
    fn tick(&self) -> Result<()>;
}

#[derive(Debug, Default)]
pub struct PgQueue;

impl Orchestrator for PgQueue {
    fn enqueue(&self, _job: Job) -> Result<JobId> {
        Err(Error::NotImplemented(
            "Postgres/SQLite durable queue insertion",
        ))
    }

    fn tick(&self) -> Result<()> {
        Err(Error::NotImplemented(
            "transactional SKIP LOCKED queue worker",
        ))
    }
}

pub trait FlowStepper: Send + Sync {
    fn advance(&self, job: &JobId, from: FlowState) -> Result<FlowState>;
}
