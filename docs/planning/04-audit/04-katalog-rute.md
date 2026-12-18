# Katalog rute dan halaman

`route:list` menampilkan 191 entri termasuk endpoint framework dan fallback. Frontend memuat 111 berkas halaman TSX dalam resolver Inertia. Satu halaman dapat dipakai beberapa rute dan sebagian rute mengembalikan JSON, file, atau redirect.

Rute operasional dikelompokkan di bawah middleware autentikasi. Izin aksi dan cakupan data diperiksa di handler/action. Rute publik aplikasi meliputi beranda, login, dan versi API. Health check `/up` terdaftar di `src/app.rs` secara terpisah dari keluaran `route:list` ini. Rute lama berkas foto klinis diarahkan ke 404.

## Publik

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/` | [`welcome::show`](../../../src/http/handlers/welcome.rs) |

## uploads

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/uploads/clinical/{*path}` | `Closure` |

## login

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/login` | [`auth::show_login`](../../../src/http/handlers/auth.rs) |
| `POST` | `/login` | [`auth::store`](../../../src/http/handlers/auth.rs) |

## logout

| Metode | URI | Handler |
|---|---|---|
| `POST` | `/logout` | [`auth::destroy`](../../../src/http/handlers/auth.rs) |

## branch-switch

| Metode | URI | Handler |
|---|---|---|
| `POST` | `/branch-switch` | [`branch_switches::store`](../../../src/http/handlers/branch_switches.rs) |

## dashboard

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/dashboard` | [`dashboard::show`](../../../src/http/handlers/dashboard.rs) |

## patients

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/patients` | [`patients::index`](../../../src/http/handlers/patients.rs) |
| `GET\|HEAD` | `/patients/membership` | [`patients::membership`](../../../src/http/handlers/patients.rs) |
| `GET\|HEAD` | `/patients/rewards` | [`patients::rewards`](../../../src/http/handlers/patients.rs) |
| `GET\|HEAD` | `/patients/history` | [`patient_visits::index`](../../../src/http/handlers/patient_visits.rs) |
| `POST` | `/patients` | [`patients::store`](../../../src/http/handlers/patients.rs) |
| `POST` | `/patients/{patient}/membership` | [`patients::update_membership`](../../../src/http/handlers/patients.rs) |

## registrations

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/registrations` | [`registrations::index`](../../../src/http/handlers/registrations.rs) |
| `GET\|HEAD` | `/registrations/history` | [`registrations::history`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations` | [`registrations::store`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations/{visit}/call` | [`registrations::call`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations/duty-sessions` | [`registrations::store_duty_session`](../../../src/http/handlers/registrations.rs) |
| `GET\|HEAD` | `/registrations/bookings` | [`registrations::bookings`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations/bookings` | [`registrations::store_booking`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations/bookings/{appointment}/check-in` | [`registrations::checkin_booking`](../../../src/http/handlers/registrations.rs) |
| `POST` | `/registrations/bookings/{appointment}/cancel` | [`registrations::cancel_booking`](../../../src/http/handlers/registrations.rs) |

## queue-display

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/queue-display` | [`registrations::queue_display`](../../../src/http/handlers/registrations.rs) |

## clinical

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/clinical/queue` | [`clinical::index`](../../../src/http/handlers/clinical.rs) |
| `GET\|HEAD` | `/clinical/history` | [`clinical::history`](../../../src/http/handlers/clinical.rs) |
| `GET\|HEAD` | `/clinical/visits/{visit}` | [`clinical::show`](../../../src/http/handlers/clinical.rs) |
| `POST` | `/clinical/visits/{visit}` | [`clinical::store`](../../../src/http/handlers/clinical.rs) |
| `POST` | `/clinical/visits/{visit}/photos` | [`clinical::store_photo`](../../../src/http/handlers/clinical.rs) |
| `POST` | `/clinical/visits/{visit}/photos/delete` | [`clinical::destroy_photo`](../../../src/http/handlers/clinical.rs) |
| `GET\|HEAD` | `/clinical/photos/{photo}` | [`clinical::photo`](../../../src/http/handlers/clinical.rs) |
| `POST` | `/clinical/visits/{visit}/addendum` | [`clinical::store_addendum`](../../../src/http/handlers/clinical.rs) |

## treatments

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/treatments/orders` | [`treatments::index`](../../../src/http/handlers/treatments.rs) |
| `POST` | `/treatments/orders/{treatment_order}/start` | [`treatments::start`](../../../src/http/handlers/treatments.rs) |
| `POST` | `/treatments/orders/{treatment_order}/complete` | [`treatments::complete`](../../../src/http/handlers/treatments.rs) |
| `GET\|HEAD` | `/treatments/master` | [`treatments::master`](../../../src/http/handlers/treatments.rs) |
| `POST` | `/treatments/master` | [`treatments::store_master`](../../../src/http/handlers/treatments.rs) |
| `GET\|HEAD` | `/treatments/commissions` | [`treatments::commissions`](../../../src/http/handlers/treatments.rs) |

## pharmacy

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/pharmacy/orders` | [`pharmacy::index`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/orders/{pharmacy_order}` | [`pharmacy::show_order`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/orders/{pharmacy_order}/edit` | [`pharmacy::edit_order`](../../../src/http/handlers/pharmacy.rs) |
| `POST` | `/pharmacy/orders/{pharmacy_order}/compound` | [`pharmacy::update_compound`](../../../src/http/handlers/pharmacy.rs) |
| `POST` | `/pharmacy/orders/{pharmacy_order}/update` | [`pharmacy::update_order`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/direct-sales` | [`pharmacy::direct_sales`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/direct-sales/create` | [`pharmacy::create_direct_sale`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/direct-sales/{pharmacy_order}` | [`pharmacy::show_direct_sale`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/direct-sales/{pharmacy_order}/edit` | [`pharmacy::edit_direct_sale`](../../../src/http/handlers/pharmacy.rs) |
| `POST` | `/pharmacy/direct-sales` | [`pharmacy::store_direct_sale`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/handovers` | [`pharmacy::handovers`](../../../src/http/handlers/pharmacy.rs) |
| `GET\|HEAD` | `/pharmacy/handovers/{pharmacy_order}` | [`pharmacy::show_handover`](../../../src/http/handlers/pharmacy.rs) |
| `POST` | `/pharmacy/orders/{pharmacy_order}/ingredient-approval` | [`pharmacy::store_ingredient_approval`](../../../src/http/handlers/pharmacy.rs) |
| `POST` | `/pharmacy/orders/{pharmacy_order}/handover` | [`pharmacy::store_handover`](../../../src/http/handlers/pharmacy.rs) |

## pos

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/pos` | [`pos::index`](../../../src/http/handlers/pos.rs) |
| `GET\|HEAD` | `/pos/reports/data` | [`pos::report_data`](../../../src/http/handlers/pos.rs) |
| `GET\|HEAD` | `/pos/reports/daily` | [`pos::daily_report`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/reports/pdf-export` | [`pos::dispatch_report_pdf`](../../../src/http/handlers/pos.rs) |
| `GET\|HEAD` | `/pos/reports/pdf-export/{export_id}/status` | [`pos::report_pdf_status`](../../../src/http/handlers/pos.rs) |
| `GET\|HEAD` | `/pos/reports/pdf-export/{export_id}/download` | [`pos::download_report_pdf`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices` | [`pos::store_invoice`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/update` | [`pos::update_invoice`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/visit-treatments` | [`pos::store_visit_treatments`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/items` | [`pos::revise_line`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/pharmacy-orders/{pharmacy_order}` | [`pos::revise_order_items`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/void` | [`pos::void_invoice`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/invoices/{invoice}/pay` | [`pos::store_payment`](../../../src/http/handlers/pos.rs) |
| `GET\|HEAD` | `/pos/refunds` | [`refunds::index`](../../../src/http/handlers/refunds.rs) |
| `POST` | `/pos/refunds` | [`refunds::store`](../../../src/http/handlers/refunds.rs) |
| `POST` | `/pos/refunds/{refund}/approve` | [`refunds::approve`](../../../src/http/handlers/refunds.rs) |
| `POST` | `/pos/sessions/open` | [`pos::open_session`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/sessions/{cashier_session}/close` | [`pos::close_session`](../../../src/http/handlers/pos.rs) |
| `POST` | `/pos/deposits` | [`deposits::store`](../../../src/http/handlers/deposits.rs) |

## finance

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/finance/deposits` | [`deposits::index`](../../../src/http/handlers/deposits.rs) |
| `GET\|HEAD` | `/finance/deposits/patients` | [`deposits::patient_options`](../../../src/http/handlers/deposits.rs) |
| `POST` | `/finance/deposits` | [`deposits::store`](../../../src/http/handlers/deposits.rs) |
| `GET\|HEAD` | `/finance/incomes` | [`finance::incomes`](../../../src/http/handlers/finance.rs) |
| `POST` | `/finance/incomes` | [`finance::store_income`](../../../src/http/handlers/finance.rs) |
| `GET\|HEAD` | `/finance/expenses` | [`finance::expenses`](../../../src/http/handlers/finance.rs) |
| `POST` | `/finance/expenses` | [`finance::store_expense`](../../../src/http/handlers/finance.rs) |
| `POST` | `/finance/expenses/{expense}/approve` | [`finance::approve_expense`](../../../src/http/handlers/finance.rs) |
| `POST` | `/finance/expenses/{expense}/reject` | [`finance::reject_expense`](../../../src/http/handlers/finance.rs) |

## inventory

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/inventory/stocks` | [`inventory::stocks`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/products` | [`inventory::products`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/products/create` | [`inventory::create_product`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/products` | [`inventory::store_product`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/products/{product}` | [`inventory::show_product`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/products/{product}/edit` | [`inventory::edit_product`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/products/{product}/update` | [`inventory::update_product`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/prices` | [`inventory::prices`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/prices/{product}` | [`inventory::update_price`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/suppliers` | [`inventory::suppliers`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/suppliers/create` | [`inventory::create_supplier`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/suppliers` | [`inventory::store_supplier`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/suppliers/{supplier}` | [`inventory::show_supplier`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/suppliers/{supplier}/edit` | [`inventory::edit_supplier`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/suppliers/{supplier}/update` | [`inventory::update_supplier`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/purchases` | [`inventory::purchases`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/purchases/create` | [`inventory::create_purchase`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/purchases` | [`inventory::store_purchase`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/purchases/{purchase_order}` | [`inventory::show_purchase`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/purchases/{purchase_order}/edit` | [`inventory::edit_purchase`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/purchases/{purchase_order}/update` | [`inventory::update_purchase`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/purchases/{purchase_order}/order` | [`inventory::order_purchase`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/purchases/{purchase_order}/receive` | [`inventory::receive_purchase`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/purchases/{purchase_order}/cancel` | [`inventory::cancel_purchase`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/receipts` | [`inventory::receipts`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/receipts/create` | [`inventory::create_receipt`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/receipts` | [`inventory::store_receipt`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/receipts/{receipt}` | [`inventory::show_receipt`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/receipts/{receipt}/approve` | [`inventory::approve_receipt`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/receipts/{receipt}/reject` | [`inventory::reject_receipt`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/mutations` | [`inventory::mutations`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/transfers/create` | [`inventory::create_transfer`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/transfers` | [`inventory::store_transfer`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/transfers/{transfer}` | [`inventory::show_transfer`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/transfers/{transfer}/approve` | [`inventory::approve_transfer`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/transfers/{transfer}/dispatch` | [`inventory::dispatch_transfer`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/transfers/{transfer}/receive` | [`inventory::receive_transfer`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/opnames` | [`inventory::opnames`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/opnames/create` | [`inventory::create_opname`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/opnames` | [`inventory::store_opname`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/opnames/{opname}` | [`inventory::show_opname`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/opnames/{opname}/approve` | [`inventory::approve_opname`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/stock-in` | [`inventory::stock_in`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/stock-in/create` | [`inventory::create_stock_in`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/stock-in` | [`inventory::store_stock_in`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/stock-out` | [`inventory::stock_out`](../../../src/http/handlers/inventory.rs) |
| `GET\|HEAD` | `/inventory/stock-out/create` | [`inventory::create_stock_out`](../../../src/http/handlers/inventory.rs) |
| `POST` | `/inventory/stock-out` | [`inventory::store_stock_out`](../../../src/http/handlers/inventory.rs) |

## hr

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/hr/employees` | [`hr::employees`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/hr/employees/create` | [`hr::create_employee`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/employees` | [`hr::store_employee`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/hr/employees/{employee}` | [`hr::show_employee`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/hr/employees/{employee}/edit` | [`hr::edit_employee`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/employees/{employee}/update` | [`hr::update_employee`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/employees/{employee}/toggle` | [`hr::toggle_employee`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/hr/roles` | [`hr::roles`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/roles/users/{target_user}` | [`hr::update_user_access_handler`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/hr/schedules` | [`hr::schedules`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/schedules` | [`hr::store_schedule`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/schedules/{schedule}/toggle` | [`hr::toggle_schedule`](../../../src/http/handlers/hr.rs) |
| `POST` | `/hr/schedules/{schedule}/delete` | [`hr::delete_schedule`](../../../src/http/handlers/hr.rs) |

## marketing

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/marketing/events` | [`marketing::events`](../../../src/http/handlers/marketing.rs) |
| `GET\|HEAD` | `/marketing/events/create` | [`marketing::create_event`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/events` | [`marketing::store_event`](../../../src/http/handlers/marketing.rs) |
| `GET\|HEAD` | `/marketing/events/{event}` | [`marketing::show_event`](../../../src/http/handlers/marketing.rs) |
| `GET\|HEAD` | `/marketing/events/{event}/edit` | [`marketing::edit_event`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/events/{event}/update` | [`marketing::update_event`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/events/{event}/toggle` | [`marketing::toggle_event`](../../../src/http/handlers/marketing.rs) |
| `GET\|HEAD` | `/marketing/event-discounts` | [`marketing::event_discounts`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/event-discounts` | [`marketing::store_event_discount`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/event-discounts/{item}/delete` | [`marketing::delete_event_discount`](../../../src/http/handlers/marketing.rs) |
| `GET\|HEAD` | `/marketing/member-discounts` | [`marketing::member_discounts`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/member-discounts` | [`marketing::store_member_discount`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/member-discounts/{discount}/toggle` | [`marketing::toggle_member_discount_handler`](../../../src/http/handlers/marketing.rs) |
| `POST` | `/marketing/member-discounts/{discount}/delete` | [`marketing::delete_member_discount_handler`](../../../src/http/handlers/marketing.rs) |

## ecommerce

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/ecommerce/allocations` | [`ecommerce::allocations`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/allocations` | [`ecommerce::store_allocation`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/allocations/{allocation}/delete` | [`ecommerce::delete_allocation`](../../../src/http/handlers/ecommerce.rs) |
| `GET\|HEAD` | `/ecommerce/orders` | [`ecommerce::orders`](../../../src/http/handlers/ecommerce.rs) |
| `GET\|HEAD` | `/ecommerce/orders/create` | [`ecommerce::create_order`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/orders` | [`ecommerce::store_order`](../../../src/http/handlers/ecommerce.rs) |
| `GET\|HEAD` | `/ecommerce/orders/{order}` | [`ecommerce::show_order`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/orders/{order}/status` | [`ecommerce::update_order_status`](../../../src/http/handlers/ecommerce.rs) |
| `GET\|HEAD` | `/ecommerce/cms` | [`ecommerce::cms`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/cms` | [`ecommerce::store_cms`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/cms/{content}/toggle` | [`ecommerce::toggle_cms`](../../../src/http/handlers/ecommerce.rs) |
| `POST` | `/ecommerce/cms/{content}/delete` | [`ecommerce::delete_cms`](../../../src/http/handlers/ecommerce.rs) |

## reports

| Metode | URI | Handler |
|---|---|---|
| `POST` | `/reports/export-log` | [`reports::record_export_handler`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/pharmacy-summary` | [`reports::pharmacy_summary`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/pharmacy-detail` | [`reports::pharmacy_detail`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/treatments` | [`reports::treatments`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/treatments-detail` | [`reports::treatments_detail`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/inventory` | [`reports::inventory`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/mutations-detail` | [`reports::mutations_detail`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/payroll` | [`reports::payroll`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/attendance` | [`reports::attendance`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/incomes` | [`reports::incomes`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/transactions` | [`reports::transactions`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/expenses` | [`reports::expenses`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/cashier` | [`reports::cashier`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/finance` | [`reports::finance`](../../../src/http/handlers/reports.rs) |
| `GET\|HEAD` | `/reports/visits` | [`reports::visits`](../../../src/http/handlers/reports.rs) |

## branches

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/branches` | [`hr::branches`](../../../src/http/handlers/hr.rs) |
| `POST` | `/branches` | [`hr::store_branch`](../../../src/http/handlers/hr.rs) |
| `POST` | `/branches/{branch}/toggle` | [`hr::toggle_branch`](../../../src/http/handlers/hr.rs) |
| `GET\|HEAD` | `/branches/permissions` | [`hr::branch_permissions`](../../../src/http/handlers/hr.rs) |
| `POST` | `/branches/permissions/toggle` | [`hr::toggle_branch_permission`](../../../src/http/handlers/hr.rs) |

## api

| Metode | URI | Handler |
|---|---|---|
| `GET\|HEAD` | `/api/version` | `Closure` |
| `ANY` | `/api/{fallback}` | `Closure` |

## broadcasting

| Metode | URI | Handler |
|---|---|---|
| `POST` | `/broadcasting/auth` | `laravel::channels::Channels` |

## _workflow

| Metode | URI | Handler |
|---|---|---|
| `GET\|POST\|HEAD` | `/_workflow/resume` | `laravel::url::accept` |

## {fallback}

| Metode | URI | Handler |
|---|---|---|
| `ANY` | `/{fallback}` | `Closure` |

## Daftar halaman Inertia

| Direktori pada `resources/js/pages` | Halaman |
|---|---|
| Akar | `Error`, `Welcome` |
| auth | `Login` |
| branches | `Index`, `Permissions` |
| clinical | `Examine`, `Queue` |
| clinical/components | `ClinicalCameraModal`, `ClinicalPhotoViewerModal`, `ResepSection` |
| dashboard | `Index` |
| ecommerce | `Allocations`, `Cms`, `OrderCreate`, `OrderDetail`, `Orders` |
| finance | `Deposits`, `Expenses`, `Incomes` |
| hr | `EmployeeCreate`, `EmployeeDetail`, `EmployeeEdit`, `Employees`, `Roles`, `Schedules` |
| inventory | `Mutations`, `OpnameCreate`, `OpnameDetail`, `Opnames`, `Prices`, `ProductCreate`, `ProductDetail`, `ProductEdit`, `Products`, `PurchaseCreate`, `PurchaseDetail`, `PurchaseEdit`, `Purchases`, `ReceiptCreate`, `ReceiptDetail`, `Receipts`, `StockAdjustmentCreate`, `StockMovements`, `Stocks`, `SupplierCreate`, `SupplierDetail`, `SupplierEdit`, `Suppliers`, `TransferCreate`, `TransferDetail` |
| marketing | `EventCreate`, `EventDetail`, `EventDiscounts`, `EventEdit`, `Events`, `MemberDiscounts` |
| patients | `Index`, `Membership`, `Rewards`, `VisitHistory` |
| pharmacy | `DirectSaleCreate`, `DirectSaleDetail`, `DirectSaleEdit`, `DirectSales`, `HandoverDetail`, `Handovers`, `Index`, `OrderDetail`, `OrderEdit` |
| pharmacy/components | `CompoundFulfillmentForm`, `OrderDetailView`, `OrderEditView`, `VisitBillingPanel` |
| pos | `Index`, `Refunds` |
| pos/components | `AddInvoiceProduct`, `CashierTerminalPanel`, `DailyCashierReportPanel`, `DesktopShortcuts`, `DesktopWindow`, `PosDesktopPanels`, `PosInvoiceEditorModal`, `PosReceiptModal`, `PosReportsPanel`, `PosSessionModals`, `PrescriptionItemDetails`, `StartMenu`, `VisitChargeDetails` |
| registrations | `Bookings`, `History`, `Index`, `QueueDisplay` |
| reports | `Attendance`, `Cashier`, `Expenses`, `Finance`, `Incomes`, `Inventory`, `MutationsDetail`, `Payroll`, `PharmacyDetail`, `PharmacySummary`, `Transactions`, `Treatments`, `TreatmentsDetail`, `Visits` |
| reports/components | `ReportChart`, `ReportToolbar` |
| treatments | `Commissions`, `Index`, `Master` |
