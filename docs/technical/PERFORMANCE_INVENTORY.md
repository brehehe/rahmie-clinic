# Inventaris aplikasi Rahmie

Audit 7 Desember 2026. Daftar diturunkan dari `navItems` dan registrasi metode HTTP pada `src/routes/web.rs` serta `src/routes/api.rs`.

## Menu dan submenu

### Dashboard

- Dashboard · `/dashboard`

### Pendaftaran

- Pendaftaran · `/registrations`
- Pendaftaran & Antrean · `/registrations`
- Daftar Booking Terjadwal · `/registrations/bookings`
- Monitor Antrean TV · `/queue-display`

### Data Pasien

- Data Pasien · `/patients`
- Master Data Pasien · `/patients`
- Posisi Anggota & Rekomendasi · `/patients/membership`
- Saldo Anggota / Reward · `/patients/rewards`

### Rekam Medis

- Rekam Medis · `/clinical/queue`
- Antrean Pemeriksaan · `/clinical/queue`
- Riwayat & Foto Before–After · `/clinical/queue?tab=history`

### Treatment / Layanan

- Treatment / Layanan · `/treatments/orders`
- Antrean Tindakan · `/treatments/orders`
- Master Tindakan & Tarif · `/treatments/master`
- Komisi Rekomendasi · `/treatments/commissions`

### Apotek

- Apotek · `/pharmacy/orders`
- Resep Masuk · `/pharmacy/orders`
- Penjualan Langsung (BP-02) · `/pharmacy/direct-sales`
- Penyerahan Barang · `/pharmacy/handovers`

### Kasir / POS

- Kasir / POS · `/pos`

### Keuangan

- Keuangan · `/finance/deposits`
- Deposit & Paket Pasien · `/finance/deposits`
- Pendapatan (Non-POS) · `/finance/incomes`
- Biaya Operasional · `/finance/expenses`

### Persediaan

- Persediaan · `/inventory/stocks`
- Stok Gudang · `/inventory/stocks`
- Produk · `/inventory/products`
- Harga Jual · `/inventory/prices`
- Supplier · `/inventory/suppliers`
- Pembelian (PO) · `/inventory/purchases`
- Penerimaan (LPB) · `/inventory/receipts`
- Mutasi Produk (BKB) · `/inventory/mutations`
- Stock Opname (STO) · `/inventory/opnames`
- Stok Masuk · `/inventory/stock-in`
- Stok Keluar · `/inventory/stock-out`

### SDM & Karyawan

- SDM & Karyawan · `/hr/employees`
- Data Karyawan & User · `/hr/employees`
- Role & Penempatan Cabang · `/hr/roles`
- Jadwal Dokter (Rutin & Ad-Hoc) · `/hr/schedules`

### Promo & Marketing

- Promo & Marketing · `/marketing/events`
- Daftar Event · `/marketing/events`
- Diskon by Event Produk · `/marketing/event-discounts`
- Diskon by Posisi Anggota · `/marketing/member-discounts`

### Ecommerce CMS

- Ecommerce CMS · `/ecommerce/allocations`
- Alokasi Stok Ecommerce · `/ecommerce/allocations`
- Katalog & Order Online · `/ecommerce/orders`
- CMS Konten & Banner · `/ecommerce/cms`

### Laporan

- Laporan · `/reports/pharmacy-summary`
- Penjualan Apotek (Rekap) · `/reports/pharmacy-summary`
- Penjualan Apotek (Detail) · `/reports/pharmacy-detail`
- Perawatan (Rekap) · `/reports/treatments`
- Perawatan (Detail) · `/reports/treatments-detail`
- Mutasi Produk (Rekap) · `/reports/inventory`
- Mutasi Produk (Detail) · `/reports/mutations-detail`
- Laporan Penggajian · `/reports/payroll`
- Laporan Absensi Karyawan · `/reports/attendance`
- Pendapatan Laporan · `/reports/incomes`
- Laporan Transaksi · `/reports/transactions`
- Biaya Laporan · `/reports/expenses`
- Kasir & Shift · `/reports/cashier`
- Keuangan & Laba Rugi · `/reports/finance`
- Kunjungan Pasien & Antrean · `/reports/visits`

### Multi Cabang

- Multi Cabang · `/branches`
- Master Cabang · `/branches`
- Pengaturan Hak Akses Menu · `/branches/permissions`

## Rute terdaftar

Health check `GET /up` didaftarkan di `src/app.rs`. Fallback web dan API mengembalikan 404. Akses tiap rute ditentukan oleh middleware, handler, dan RBAC.

### WEB · 166 rute

- `GET /` · `welcome::show`
- `GET /login` · `auth::show_login`
- `POST /login` · `auth::store`
- `POST /logout` · `auth::destroy`
- `POST /branch-switch` · `branch_switches::store`
- `GET /dashboard` · `dashboard::show`
- `GET /patients` · `patients::index`
- `GET /patients/membership` · `patients::membership`
- `GET /patients/rewards` · `patients::rewards`
- `POST /patients` · `patients::store`
- `POST /patients/{patient}/membership` · `patients::update_membership`
- `GET /registrations` · `registrations::index`
- `POST /registrations` · `registrations::store`
- `POST /registrations/{visit}/call` · `registrations::call`
- `POST /registrations/duty-sessions` · `registrations::store_duty_session`
- `GET /registrations/bookings` · `registrations::bookings`
- `POST /registrations/bookings` · `registrations::store_booking`
- `POST /registrations/bookings/{appointment}/check-in` · `registrations::checkin_booking`
- `POST /registrations/bookings/{appointment}/cancel` · `registrations::cancel_booking`
- `GET /queue-display` · `registrations::queue_display`
- `GET /clinical/queue` · `clinical::index`
- `GET /clinical/visits/{visit}` · `clinical::show`
- `POST /clinical/visits/{visit}` · `clinical::store`
- `GET /treatments/orders` · `treatments::index`
- `POST /treatments/orders/{order}/start` · `treatments::start`
- `POST /treatments/orders/{order}/complete` · `treatments::complete`
- `GET /treatments/master` · `treatments::master`
- `POST /treatments/master` · `treatments::store_master`
- `GET /treatments/commissions` · `treatments::commissions`
- `GET /pharmacy/orders` · `pharmacy::index`
- `GET /pharmacy/orders/{pharmacy_order}` · `pharmacy::show_order`
- `GET /pharmacy/orders/{pharmacy_order}/edit` · `pharmacy::edit_order`
- `POST /pharmacy/orders/{pharmacy_order}/update` · `pharmacy::update_order`
- `GET /pharmacy/direct-sales` · `pharmacy::direct_sales`
- `GET /pharmacy/direct-sales/create` · `pharmacy::create_direct_sale`
- `GET /pharmacy/direct-sales/{pharmacy_order}` · `pharmacy::show_direct_sale`
- `GET /pharmacy/direct-sales/{pharmacy_order}/edit` · `pharmacy::edit_direct_sale`
- `POST /pharmacy/direct-sales` · `pharmacy::store_direct_sale`
- `GET /pharmacy/handovers` · `pharmacy::handovers`
- `GET /pharmacy/handovers/{pharmacy_order}` · `pharmacy::show_handover`
- `POST /pharmacy/orders/{pharmacy_order}/handover` · `pharmacy::store_handover`
- `GET /pos` · `pos::index`
- `GET /pos/reports/data` · `pos::report_data`
- `POST /pos/reports/pdf-export` · `pos::dispatch_report_pdf`
- `GET /pos/reports/pdf-export/{export_id}/status` · `pos::report_pdf_status`
- `GET /pos/reports/pdf-export/{export_id}/download` · `pos::download_report_pdf`
- `POST /pos/invoices` · `pos::store_invoice`
- `POST /pos/invoices/{invoice}/update` · `pos::update_invoice`
- `POST /pos/invoices/{invoice}/void` · `pos::void_invoice`
- `POST /pos/invoices/{invoice}/pay` · `pos::store_payment`
- `POST /pos/sessions/open` · `pos::open_session`
- `POST /pos/sessions/{cashier_session}/close` · `pos::close_session`
- `POST /pos/deposits` · `deposits::store`
- `GET /finance/deposits` · `deposits::index`
- `POST /finance/deposits` · `deposits::store`
- `GET /finance/incomes` · `finance::incomes`
- `POST /finance/incomes` · `finance::store_income`
- `GET /finance/expenses` · `finance::expenses`
- `POST /finance/expenses` · `finance::store_expense`
- `POST /finance/expenses/{expense}/approve` · `finance::approve_expense`
- `POST /finance/expenses/{expense}/reject` · `finance::reject_expense`
- `GET /inventory/stocks` · `inventory::stocks`
- `GET /inventory/products` · `inventory::products`
- `GET /inventory/products/create` · `inventory::create_product`
- `POST /inventory/products` · `inventory::store_product`
- `GET /inventory/products/{product}` · `inventory::show_product`
- `GET /inventory/products/{product}/edit` · `inventory::edit_product`
- `POST /inventory/products/{product}/update` · `inventory::update_product`
- `GET /inventory/prices` · `inventory::prices`
- `POST /inventory/prices/{product}` · `inventory::update_price`
- `GET /inventory/suppliers` · `inventory::suppliers`
- `GET /inventory/suppliers/create` · `inventory::create_supplier`
- `POST /inventory/suppliers` · `inventory::store_supplier`
- `GET /inventory/suppliers/{supplier}` · `inventory::show_supplier`
- `GET /inventory/suppliers/{supplier}/edit` · `inventory::edit_supplier`
- `POST /inventory/suppliers/{supplier}/update` · `inventory::update_supplier`
- `GET /inventory/purchases` · `inventory::purchases`
- `GET /inventory/purchases/create` · `inventory::create_purchase`
- `POST /inventory/purchases` · `inventory::store_purchase`
- `GET /inventory/purchases/{purchase_order}` · `inventory::show_purchase`
- `GET /inventory/purchases/{purchase_order}/edit` · `inventory::edit_purchase`
- `POST /inventory/purchases/{purchase_order}/update` · `inventory::update_purchase`
- `POST /inventory/purchases/{purchase_order}/order` · `inventory::order_purchase`
- `POST /inventory/purchases/{purchase_order}/receive` · `inventory::receive_purchase`
- `POST /inventory/purchases/{purchase_order}/cancel` · `inventory::cancel_purchase`
- `GET /inventory/receipts` · `inventory::receipts`
- `GET /inventory/receipts/create` · `inventory::create_receipt`
- `POST /inventory/receipts` · `inventory::store_receipt`
- `GET /inventory/receipts/{receipt}` · `inventory::show_receipt`
- `POST /inventory/receipts/{receipt}/approve` · `inventory::approve_receipt`
- `POST /inventory/receipts/{receipt}/reject` · `inventory::reject_receipt`
- `GET /inventory/mutations` · `inventory::mutations`
- `GET /inventory/transfers/create` · `inventory::create_transfer`
- `POST /inventory/transfers` · `inventory::store_transfer`
- `GET /inventory/transfers/{transfer}` · `inventory::show_transfer`
- `POST /inventory/transfers/{transfer}/dispatch` · `inventory::dispatch_transfer`
- `POST /inventory/transfers/{transfer}/receive` · `inventory::receive_transfer`
- `GET /inventory/opnames` · `inventory::opnames`
- `GET /inventory/opnames/create` · `inventory::create_opname`
- `POST /inventory/opnames` · `inventory::store_opname`
- `GET /inventory/opnames/{opname}` · `inventory::show_opname`
- `POST /inventory/opnames/{opname}/approve` · `inventory::approve_opname`
- `GET /inventory/stock-in` · `inventory::stock_in`
- `GET /inventory/stock-in/create` · `inventory::create_stock_in`
- `POST /inventory/stock-in` · `inventory::store_stock_in`
- `GET /inventory/stock-out` · `inventory::stock_out`
- `GET /inventory/stock-out/create` · `inventory::create_stock_out`
- `POST /inventory/stock-out` · `inventory::store_stock_out`
- `GET /hr/employees` · `hr::employees`
- `GET /hr/employees/create` · `hr::create_employee`
- `POST /hr/employees` · `hr::store_employee`
- `GET /hr/employees/{employee}` · `hr::show_employee`
- `GET /hr/employees/{employee}/edit` · `hr::edit_employee`
- `POST /hr/employees/{employee}/update` · `hr::update_employee`
- `POST /hr/employees/{employee}/toggle` · `hr::toggle_employee`
- `GET /hr/roles` · `hr::roles`
- `POST /hr/roles/users/{target_user}` · `hr::update_user_access_handler`
- `GET /hr/schedules` · `hr::schedules`
- `POST /hr/schedules` · `hr::store_schedule`
- `POST /hr/schedules/{schedule}/toggle` · `hr::toggle_schedule`
- `POST /hr/schedules/{schedule}/delete` · `hr::delete_schedule`
- `GET /marketing/events` · `marketing::events`
- `GET /marketing/events/create` · `marketing::create_event`
- `POST /marketing/events` · `marketing::store_event`
- `GET /marketing/events/{event}` · `marketing::show_event`
- `GET /marketing/events/{event}/edit` · `marketing::edit_event`
- `POST /marketing/events/{event}/update` · `marketing::update_event`
- `POST /marketing/events/{event}/toggle` · `marketing::toggle_event`
- `GET /marketing/event-discounts` · `marketing::event_discounts`
- `POST /marketing/event-discounts` · `marketing::store_event_discount`
- `POST /marketing/event-discounts/{item}/delete` · `marketing::delete_event_discount`
- `GET /marketing/member-discounts` · `marketing::member_discounts`
- `POST /marketing/member-discounts` · `marketing::store_member_discount`
- `POST /marketing/member-discounts/{discount}/toggle` · `marketing::toggle_member_discount_handler`
- `POST /marketing/member-discounts/{discount}/delete` · `marketing::delete_member_discount_handler`
- `GET /ecommerce/allocations` · `ecommerce::allocations`
- `POST /ecommerce/allocations` · `ecommerce::store_allocation`
- `POST /ecommerce/allocations/{allocation}/delete` · `ecommerce::delete_allocation`
- `GET /ecommerce/orders` · `ecommerce::orders`
- `GET /ecommerce/orders/create` · `ecommerce::create_order`
- `POST /ecommerce/orders` · `ecommerce::store_order`
- `GET /ecommerce/orders/{order}` · `ecommerce::show_order`
- `POST /ecommerce/orders/{order}/status` · `ecommerce::update_order_status`
- `GET /ecommerce/cms` · `ecommerce::cms`
- `POST /ecommerce/cms` · `ecommerce::store_cms`
- `POST /ecommerce/cms/{content}/toggle` · `ecommerce::toggle_cms`
- `POST /ecommerce/cms/{content}/delete` · `ecommerce::delete_cms`
- `GET /reports/pharmacy-summary` · `reports::pharmacy_summary`
- `GET /reports/pharmacy-detail` · `reports::pharmacy_detail`
- `GET /reports/treatments` · `reports::treatments`
- `GET /reports/treatments-detail` · `reports::treatments_detail`
- `GET /reports/inventory` · `reports::inventory`
- `GET /reports/mutations-detail` · `reports::mutations_detail`
- `GET /reports/payroll` · `reports::payroll`
- `GET /reports/attendance` · `reports::attendance`
- `GET /reports/incomes` · `reports::incomes`
- `GET /reports/transactions` · `reports::transactions`
- `GET /reports/expenses` · `reports::expenses`
- `GET /reports/cashier` · `reports::cashier`
- `GET /reports/finance` · `reports::finance`
- `GET /reports/visits` · `reports::visits`
- `GET /branches` · `hr::branches`
- `POST /branches` · `hr::store_branch`
- `POST /branches/{branch}/toggle` · `hr::toggle_branch`
- `GET /branches/permissions` · `hr::branch_permissions`
- `POST /branches/permissions/toggle` · `hr::toggle_branch_permission`

### API · 1 rute

- `GET /api/version` · `handler inline`

## Tabel dan foreign key

Inventaris katalog PostgreSQL 17.11. Rincian menyebut tabel tujuan dan nama constraint.

- `appointments` → `branches` (`appointments_branch_id_foreign`), `companies` (`appointments_company_id_foreign`), `patients` (`appointments_patient_id_foreign`), `users` (`appointments_consultant_id_foreign`)
- `audit_logs`
- `branches` → `companies` (`branches_company_id_foreign`)
- `cache`
- `cache_locks`
- `cashier_sessions` → `branches` (`cashier_sessions_branch_id_foreign`), `users` (`cashier_sessions_cashier_id_foreign`)
- `cms_contents` → `companies` (`cms_contents_company_id_fkey`)
- `commissions` → `branches` (`commissions_branch_id_foreign`), `users` (`commissions_employee_user_id_foreign`)
- `companies`
- `departments` → `companies` (`departments_company_id_foreign`)
- `deposit_transactions` → `branches` (`deposit_transactions_branch_id_foreign`), `deposits` (`deposit_transactions_deposit_id_foreign`)
- `deposits` → `branches` (`deposits_branch_id_foreign`), `companies` (`deposits_company_id_foreign`), `patients` (`deposits_patient_id_foreign`)
- `doctor_duty_sessions` → `branches` (`doctor_duty_sessions_branch_id_foreign`), `users` (`doctor_duty_sessions_doctor_id_foreign`)
- `doctor_schedules` → `branches` (`doctor_schedules_branch_id_foreign`), `users` (`doctor_schedules_doctor_id_foreign`)
- `document_sequences` → `branches` (`document_sequences_branch_id_foreign`), `companies` (`document_sequences_company_id_foreign`)
- `employees` → `branches` (`employees_branch_id_foreign`), `companies` (`employees_company_id_foreign`), `departments` (`employees_department_id_foreign`), `positions` (`employees_position_id_foreign`), `users` (`employees_user_id_foreign`)
- `expense_categories` → `companies` (`expense_categories_company_id_foreign`)
- `expenses` → `branches` (`expenses_branch_id_foreign`), `expense_categories` (`expenses_category_id_foreign`)
- `failed_jobs`
- `goods_receipts` → `purchase_orders` (`goods_receipts_purchase_order_id_foreign`), `suppliers` (`goods_receipts_supplier_id_foreign`), `warehouses` (`goods_receipts_warehouse_id_foreign`)
- `handovers` → `branches` (`handovers_branch_id_foreign`), `invoices` (`handovers_invoice_id_foreign`), `pharmacy_orders` (`handovers_pharmacy_order_id_foreign`), `users` (`handovers_handed_over_by_foreign`)
- `income_categories` → `companies` (`income_categories_company_id_foreign`)
- `incomes` → `branches` (`incomes_branch_id_foreign`), `income_categories` (`incomes_category_id_foreign`)
- `invoice_items` → `invoices` (`invoice_items_invoice_id_foreign`)
- `invoices` → `branches` (`invoices_branch_id_foreign`), `companies` (`invoices_company_id_foreign`), `patients` (`invoices_patient_id_foreign`), `visits` (`invoices_visit_id_foreign`)
- `job_batch_jobs`
- `job_batches`
- `jobs`
- `leave_requests` → `employees` (`leave_requests_employee_id_foreign`), `leave_types` (`leave_requests_leave_type_id_foreign`)
- `leave_types` → `companies` (`leave_types_company_id_foreign`)
- `medical_record_addenda` → `medical_records` (`medical_record_addenda_medical_record_id_foreign`), `users` (`medical_record_addenda_doctor_id_foreign`)
- `medical_records` → `branches` (`medical_records_branch_id_foreign`), `companies` (`medical_records_company_id_foreign`), `patients` (`medical_records_patient_id_foreign`), `users` (`medical_records_doctor_id_foreign`), `visits` (`medical_records_visit_id_foreign`)
- `member_reward_ledger` → `patients` (`member_reward_ledger_patient_id_foreign`)
- `member_tier_discounts` → `companies` (`member_tier_discounts_company_id_fkey`)
- `memberships` → `companies` (`memberships_company_id_foreign`)
- `migrations`
- `online_order_items` → `online_orders` (`online_order_items_online_order_id_fkey`), `products` (`online_order_items_product_id_fkey`)
- `online_orders` → `companies` (`online_orders_company_id_foreign`)
- `online_stock_allocations` → `products` (`online_stock_allocations_product_id_foreign`), `warehouses` (`online_stock_allocations_warehouse_id_foreign`)
- `package_usages` → `patient_packages` (`package_usages_patient_package_id_foreign`), `treatment_order_items` (`package_usages_treatment_order_item_id_foreign`)
- `patient_allergies` → `patients` (`patient_allergies_patient_id_foreign`)
- `patient_packages` → `branches` (`patient_packages_branch_id_foreign`), `invoices` (`patient_packages_invoice_id_foreign`), `patients` (`patient_packages_patient_id_foreign`), `treatment_packages` (`patient_packages_treatment_package_id_foreign`)
- `patients` → `branches` (`patients_origin_branch_id_foreign`), `companies` (`patients_company_id_foreign`), `memberships` (`patients_membership_id_foreign`)
- `payment_allocations` → `invoices` (`payment_allocations_invoice_id_foreign`), `payments` (`payment_allocations_payment_id_foreign`)
- `payments` → `branches` (`payments_branch_id_foreign`), `cashier_sessions` (`payments_cashier_session_id_foreign`), `patients` (`payments_patient_id_foreign`), `users` (`payments_processed_by_foreign`)
- `permissions`
- `pharmacy_order_items` → `pharmacy_orders` (`pharmacy_order_items_pharmacy_order_id_foreign`)
- `pharmacy_orders` → `branches` (`pharmacy_orders_branch_id_foreign`), `patients` (`pharmacy_orders_patient_id_foreign`), `prescriptions` (`pharmacy_orders_prescription_id_foreign`), `users` (`pharmacy_orders_pharmacist_id_foreign`), `visits` (`pharmacy_orders_visit_id_foreign`)
- `positions` → `companies` (`positions_company_id_foreign`), `departments` (`positions_department_id_foreign`)
- `prescription_items` → `prescriptions` (`prescription_items_prescription_id_foreign`)
- `prescriptions` → `branches` (`prescriptions_branch_id_foreign`), `patients` (`prescriptions_patient_id_foreign`), `users` (`prescriptions_doctor_id_foreign`), `visits` (`prescriptions_visit_id_foreign`)
- `product_batches` → `products` (`product_batches_product_id_foreign`)
- `product_categories` → `companies` (`product_categories_company_id_foreign`)
- `product_stocks` → `product_batches` (`product_stocks_product_batch_id_foreign`), `products` (`product_stocks_product_id_foreign`), `warehouses` (`product_stocks_warehouse_id_foreign`)
- `products` → `companies` (`products_company_id_foreign`), `product_categories` (`products_category_id_foreign`)
- `promotion_items` → `promotions` (`promotion_items_promotion_id_foreign`)
- `promotions` → `companies` (`promotions_company_id_foreign`)
- `purchase_order_items` → `products` (`purchase_order_items_product_id_foreign`), `purchase_orders` (`purchase_order_items_purchase_order_id_foreign`)
- `purchase_orders` → `companies` (`purchase_orders_company_id_foreign`), `suppliers` (`purchase_orders_supplier_id_foreign`), `warehouses` (`purchase_orders_warehouse_id_foreign`)
- `refunds` → `branches` (`refunds_branch_id_foreign`), `invoices` (`refunds_invoice_id_foreign`), `payments` (`refunds_payment_id_foreign`), `users` (`refunds_requested_by_foreign`)
- `role_permissions` → `permissions` (`role_permissions_permission_id_foreign`), `roles` (`role_permissions_role_id_foreign`)
- `roles` → `companies` (`roles_company_id_foreign`)
- `sessions`
- `stock_movements` → `product_batches` (`stock_movements_product_batch_id_foreign`), `products` (`stock_movements_product_id_foreign`), `warehouses` (`stock_movements_warehouse_id_foreign`)
- `stock_opname_items` → `products` (`stock_opname_items_product_id_foreign`), `stock_opnames` (`stock_opname_items_stock_opname_id_foreign`)
- `stock_opnames` → `warehouses` (`stock_opnames_warehouse_id_foreign`)
- `stock_reservations` → `product_batches` (`stock_reservations_product_batch_id_foreign`), `products` (`stock_reservations_product_id_foreign`), `warehouses` (`stock_reservations_warehouse_id_foreign`)
- `stock_transfer_items` → `product_batches` (`stock_transfer_items_product_batch_id_foreign`), `products` (`stock_transfer_items_product_id_foreign`), `stock_transfers` (`stock_transfer_items_stock_transfer_id_foreign`)
- `stock_transfers` → `warehouses` (`stock_transfers_destination_warehouse_id_foreign`), `warehouses` (`stock_transfers_source_warehouse_id_foreign`)
- `suppliers` → `companies` (`suppliers_company_id_foreign`)
- `treatment_categories` → `companies` (`treatment_categories_company_id_foreign`)
- `treatment_order_items` → `treatment_orders` (`treatment_order_items_treatment_order_id_foreign`), `treatments` (`treatment_order_items_treatment_id_foreign`), `users` (`treatment_order_items_assigned_executor_id_foreign`)
- `treatment_orders` → `branches` (`treatment_orders_branch_id_foreign`), `patients` (`treatment_orders_patient_id_foreign`), `users` (`treatment_orders_doctor_id_foreign`), `visits` (`treatment_orders_visit_id_foreign`)
- `treatment_packages` → `companies` (`treatment_packages_company_id_foreign`), `treatments` (`treatment_packages_treatment_id_foreign`)
- `treatments` → `companies` (`treatments_company_id_foreign`), `treatment_categories` (`treatments_category_id_foreign`)
- `user_branches` → `branches` (`user_branches_branch_id_foreign`), `users` (`user_branches_user_id_foreign`)
- `user_roles` → `roles` (`user_roles_role_id_foreign`), `users` (`user_roles_user_id_foreign`)
- `users`
- `visits` → `appointments` (`visits_appointment_id_foreign`), `branches` (`visits_branch_id_foreign`), `companies` (`visits_company_id_foreign`), `patients` (`visits_patient_id_foreign`), `users` (`visits_consultant_id_foreign`)
- `warehouses` → `branches` (`warehouses_branch_id_foreign`), `companies` (`warehouses_company_id_foreign`)
