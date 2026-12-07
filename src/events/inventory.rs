use laravel::event::Event;
use laravel::str::Uuid;

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.inventory"))]
pub struct StockTransferDispatched {
    pub branch_id: Uuid,
    pub transfer_id: Uuid,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.inventory"))]
pub struct StockTransferReceived {
    pub branch_id: Uuid,
    pub transfer_id: Uuid,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.inventory"))]
pub struct StockOpnameCompleted {
    pub branch_id: Uuid,
    pub opname_id: Uuid,
}
