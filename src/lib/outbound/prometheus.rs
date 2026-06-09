use crate::domain::channels::ports::UserMetrics;

#[derive(Clone)]
pub struct Prometheus;
impl Prometheus {
    pub fn new() -> Self {
        Self
    }
}

impl UserMetrics for Prometheus {
    async fn recorded_user_creation_failure(&self) {}
    async fn recorded_user_creation_success(&self) {}
}
