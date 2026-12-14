use laravel::event::Event;
use laravel::str::Uuid;

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.doctor"))]
pub struct VisitAssigned {
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub queue_number: i32,
}

#[derive(Event)]
#[event(broadcast(
    name = "queue.patient.called",
    private = "branches.{branch_id}.queue-display",
    immediately
))]
pub struct QueuePatientCalled {
    pub(crate) branch_id: Uuid,
    pub visit_id: Uuid,
    pub call_timestamp: i64,
    pub queue_code: String,
    pub poli_name: String,
    pub patient_first_name: Option<String>,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.cashier"))]
pub struct TreatmentOrdered {
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub treatment_order_id: Uuid,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.pharmacy"))]
pub struct PrescriptionCreated {
    pub branch_id: Uuid,
    pub visit_id: Uuid,
    pub prescription_id: Uuid,
}
