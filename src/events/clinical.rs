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
