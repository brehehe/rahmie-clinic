use laravel::event::{Event, listener};

use crate::events::clinical::VisitAssigned;

#[listener]
pub async fn log_visit_assigned(event: Event<VisitAssigned>) {
    tracing::info!(
        branch_id = %event.branch_id,
        visit_id = %event.visit_id,
        queue_number = event.queue_number,
        "Visit assigned to doctor queue"
    );
}
