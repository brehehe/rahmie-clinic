use laravel::event::Event;
use laravel::str::Uuid;

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.cashier"))]
pub struct InvoiceCreated {
    pub branch_id: Uuid,
    pub invoice_id: Uuid,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.pharmacy"))]
pub struct PaymentConfirmed {
    pub branch_id: Uuid,
    pub invoice_id: Uuid,
}

#[derive(Event)]
#[event(broadcast(private = "branches.{branch_id}.pharmacy"))]
pub struct ProductsHandedOver {
    pub branch_id: Uuid,
    pub pharmacy_order_id: Uuid,
}
