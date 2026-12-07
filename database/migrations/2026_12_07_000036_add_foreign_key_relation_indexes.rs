use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 3M-row tables: payment_allocations, payments, invoices
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_payment_allocations_payment_id ON payment_allocations (payment_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_payments_patient_id ON payments (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_payments_processed_by ON payments (processed_by)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_invoices_visit_id ON invoices (visit_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_invoices_company_id ON invoices (company_id)").update().await?;

    // Pharmacy, Treatment, Clinical & Visits relations
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_patient_id ON pharmacy_orders (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_visit_id ON pharmacy_orders (visit_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_pharmacy_orders_prescription_id ON pharmacy_orders (prescription_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_orders_patient_id ON treatment_orders (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_orders_visit_id ON treatment_orders (visit_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_orders_doctor_id ON treatment_orders (doctor_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_order_items_treatment_id ON treatment_order_items (treatment_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_treatment_order_items_executor_id ON treatment_order_items (assigned_executor_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_prescriptions_patient_id ON prescriptions (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_prescriptions_visit_id ON prescriptions (visit_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_prescriptions_doctor_id ON prescriptions (doctor_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_prescription_items_prescription_id ON prescription_items (prescription_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_medical_records_branch_id ON medical_records (branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_medical_records_doctor_id ON medical_records (doctor_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_medical_record_addenda_mr_id ON medical_record_addenda (medical_record_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_visits_appointment_id ON visits (appointment_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_appointments_patient_id ON appointments (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_appointments_consultant_id ON appointments (consultant_id)").update().await?;

    // Patients & Packages
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_patients_origin_branch_id ON patients (origin_branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_patients_membership_id ON patients (membership_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_patient_allergies_patient_id ON patient_allergies (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_patient_packages_patient_id ON patient_packages (patient_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_patient_packages_invoice_id ON patient_packages (invoice_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_package_usages_patient_package_id ON package_usages (patient_package_id)").update().await?;

    // Finance, Refunds, Handovers, Deposits
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_incomes_category_id ON incomes (category_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_expenses_category_id ON expenses (category_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_refunds_branch_id ON refunds (branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_refunds_invoice_id ON refunds (invoice_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_refunds_payment_id ON refunds (payment_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_handovers_branch_id ON handovers (branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_handovers_invoice_id ON handovers (invoice_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_deposit_transactions_deposit_id ON deposit_transactions (deposit_id)").update().await?;

    // Inventory & Purchasing
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_movements_product_id ON stock_movements (product_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_movements_batch_id ON stock_movements (product_batch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_product_stocks_batch_id ON product_stocks (product_batch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_purchase_orders_supplier_id ON purchase_orders (supplier_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_purchase_orders_warehouse_id ON purchase_orders (warehouse_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_purchase_order_items_product_id ON purchase_order_items (product_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_goods_receipts_po_id ON goods_receipts (purchase_order_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_goods_receipts_supplier_id ON goods_receipts (supplier_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_goods_receipts_warehouse_id ON goods_receipts (warehouse_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_transfers_src_wh_id ON stock_transfers (source_warehouse_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_transfers_dst_wh_id ON stock_transfers (destination_warehouse_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_transfer_items_product_id ON stock_transfer_items (product_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_opnames_warehouse_id ON stock_opnames (warehouse_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_opname_items_product_id ON stock_opname_items (product_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_stock_reservations_wh_prod ON stock_reservations (warehouse_id, product_id)").update().await?;

    // HR, RBAC, Ecommerce
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_employees_branch_id ON employees (branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_employees_department_id ON employees (department_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_employees_position_id ON employees (position_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_employees_user_id ON employees (user_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_leave_requests_employee_id ON leave_requests (employee_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_leave_requests_leave_type_id ON leave_requests (leave_type_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_doctor_schedules_doctor_id ON doctor_schedules (doctor_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_user_branches_branch_id ON user_branches (branch_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_user_roles_role_id ON user_roles (role_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_role_permissions_permission_id ON role_permissions (permission_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_online_order_items_order_id ON online_order_items (online_order_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_online_order_items_product_id ON online_order_items (product_id)").update().await?;
    db::query!(tx, "CREATE INDEX IF NOT EXISTS idx_online_stock_allocations_product_id ON online_stock_allocations (product_id)").update().await?;

    Ok(())
}
