use laravel::auth::Authenticate;
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    auth, branch_switches, clinical, dashboard, deposits, ecommerce, finance, hr, inventory, marketing, patient_visits,
    patients, pharmacy, pos, refunds, registrations, reports, treatments, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/uploads/clinical/{*path}", async || laravel::abort(404));

    route.get("/login", auth::show_login);
    route.get("/logout", async || Redirect::to("/login"));
    route
        .post("/login", auth::store)
        .middleware(Throttle::per_minute(5).bucket("login"));

    route.middleware(Authenticate).group(|auth_routes| {
        auth_routes.post("/logout", auth::destroy);
        auth_routes.post("/branch-switch", branch_switches::store);
        auth_routes.get("/dashboard", dashboard::show);

        auth_routes.get("/patients", patients::index);
        auth_routes.get("/patients/membership", patients::membership);
        auth_routes.get("/patients/rewards", patients::rewards);
        auth_routes.get("/patients/history", patient_visits::index);
        auth_routes.post("/patients", patients::store);
        auth_routes.post("/patients/{patient}/membership", patients::update_membership);

        auth_routes.get("/registrations", registrations::index);
        auth_routes.get("/registrations/history", registrations::history);
        auth_routes.post("/registrations", registrations::store);
        auth_routes.post("/registrations/{visit}/call", registrations::call);
        auth_routes.post("/registrations/duty-sessions", registrations::store_duty_session);
        auth_routes.get("/registrations/bookings", registrations::bookings);
        auth_routes.post("/registrations/bookings", registrations::store_booking);
        auth_routes.post(
            "/registrations/bookings/{appointment}/check-in",
            registrations::checkin_booking,
        );
        auth_routes.post(
            "/registrations/bookings/{appointment}/cancel",
            registrations::cancel_booking,
        );
        auth_routes.get("/queue-display", registrations::queue_display);

        auth_routes.get("/clinical/queue", clinical::index);
        auth_routes.get("/clinical/history", clinical::history);
        auth_routes.get("/clinical/visits/{visit}", clinical::show);
        auth_routes.post("/clinical/visits/{visit}", clinical::store);
        auth_routes.post("/clinical/visits/{visit}/photos", clinical::store_photo);
        auth_routes.post("/clinical/visits/{visit}/photos/delete", clinical::destroy_photo);
        auth_routes.get("/clinical/photos/{photo}", clinical::photo);
        auth_routes.post("/clinical/visits/{visit}/addendum", clinical::store_addendum);
        auth_routes.post("/clinical/visits/{visit}/allergies", clinical::store_allergy);
        auth_routes.post("/clinical/visits/{visit}/allergies/delete", clinical::destroy_allergy);

        auth_routes.get("/treatments/orders", treatments::index);
        auth_routes.post("/treatments/orders/{treatment_order}/start", treatments::start);
        auth_routes.post("/treatments/orders/{treatment_order}/complete", treatments::complete);
        auth_routes.get("/treatments/master", treatments::master);
        auth_routes.post("/treatments/master", treatments::store_master);
        auth_routes.post("/treatments/master/{treatment}/update", treatments::update_master);
        auth_routes.post("/treatments/master/{treatment}/stock", treatments::adjust_master_stock);
        auth_routes.get("/treatments/commissions", treatments::commissions);

        auth_routes.get("/pharmacy/orders", pharmacy::index);
        auth_routes.get("/pharmacy/orders/{pharmacy_order}", pharmacy::show_order);
        auth_routes.get("/pharmacy/orders/{pharmacy_order}/edit", pharmacy::edit_order);
        auth_routes.post("/pharmacy/orders/{pharmacy_order}/compound", pharmacy::update_compound);
        auth_routes.post("/pharmacy/orders/{pharmacy_order}/update", pharmacy::update_order);
        auth_routes.get("/pharmacy/direct-sales", pharmacy::direct_sales);
        auth_routes.get("/pharmacy/direct-sales/create", pharmacy::create_direct_sale);
        auth_routes.get("/pharmacy/direct-sales/{pharmacy_order}", pharmacy::show_direct_sale);
        auth_routes.get(
            "/pharmacy/direct-sales/{pharmacy_order}/edit",
            pharmacy::edit_direct_sale,
        );
        auth_routes.post("/pharmacy/direct-sales", pharmacy::store_direct_sale);
        auth_routes.get("/pharmacy/handovers", pharmacy::handovers);
        auth_routes.get("/pharmacy/handovers/{pharmacy_order}", pharmacy::show_handover);
        auth_routes.post(
            "/pharmacy/orders/{pharmacy_order}/ingredient-approval",
            pharmacy::store_ingredient_approval,
        );
        auth_routes.post("/pharmacy/orders/{pharmacy_order}/handover", pharmacy::store_handover);

        auth_routes.get("/pos", pos::index);
        auth_routes.get("/pos/reports/data", pos::report_data);
        auth_routes.get("/pos/reports/daily", pos::daily_report);
        auth_routes.post("/pos/reports/pdf-export", pos::dispatch_report_pdf);
        auth_routes.get("/pos/reports/pdf-export/{export_id}/status", pos::report_pdf_status);
        auth_routes.get("/pos/reports/pdf-export/{export_id}/download", pos::download_report_pdf);
        auth_routes.post("/pos/invoices", pos::store_invoice);
        auth_routes.post("/pos/invoices/{invoice}/update", pos::update_invoice);
        auth_routes.post("/pos/invoices/{invoice}/visit-treatments", pos::store_visit_treatments);
        auth_routes.post("/pos/invoices/{invoice}/items", pos::revise_line);
        auth_routes.post(
            "/pos/invoices/{invoice}/pharmacy-orders/{pharmacy_order}",
            pos::revise_order_items,
        );
        auth_routes.post("/pos/invoices/{invoice}/void", pos::void_invoice);
        auth_routes.post("/pos/invoices/{invoice}/pay", pos::store_payment);
        auth_routes.get("/pos/refunds", refunds::index);
        auth_routes.post("/pos/refunds", refunds::store);
        auth_routes.post("/pos/refunds/{refund}/approve", refunds::approve);
        auth_routes.post("/pos/sessions/open", pos::open_session);
        auth_routes.post("/pos/sessions/{cashier_session}/close", pos::close_session);
        auth_routes.post("/pos/deposits", deposits::store);

        auth_routes.get("/finance/deposits", deposits::index);
        auth_routes.get("/finance/deposits/patients", deposits::patient_options);
        auth_routes.post("/finance/deposits", deposits::store);
        auth_routes.get("/finance/incomes", finance::incomes);
        auth_routes.post("/finance/incomes", finance::store_income);
        auth_routes.get("/finance/expenses", finance::expenses);
        auth_routes.post("/finance/expenses", finance::store_expense);
        auth_routes.post("/finance/expenses/{expense}/approve", finance::approve_expense);
        auth_routes.post("/finance/expenses/{expense}/reject", finance::reject_expense);

        auth_routes.get("/inventory/stocks", inventory::stocks);
        auth_routes.get("/inventory/products", inventory::products);
        auth_routes.get("/inventory/products/create", inventory::create_product);
        auth_routes.post("/inventory/products", inventory::store_product);
        auth_routes.get("/inventory/products/{product}", inventory::show_product);
        auth_routes.get("/inventory/products/{product}/edit", inventory::edit_product);
        auth_routes.post("/inventory/products/{product}/update", inventory::update_product);
        auth_routes.get("/inventory/prices", inventory::prices);
        auth_routes.post("/inventory/prices/{product}", inventory::update_price);
        auth_routes.get("/inventory/suppliers", inventory::suppliers);
        auth_routes.get("/inventory/suppliers/create", inventory::create_supplier);
        auth_routes.post("/inventory/suppliers", inventory::store_supplier);
        auth_routes.get("/inventory/suppliers/{supplier}", inventory::show_supplier);
        auth_routes.get("/inventory/suppliers/{supplier}/edit", inventory::edit_supplier);
        auth_routes.post("/inventory/suppliers/{supplier}/update", inventory::update_supplier);
        auth_routes.get("/inventory/purchases", inventory::purchases);
        auth_routes.get("/inventory/purchases/create", inventory::create_purchase);
        auth_routes.post("/inventory/purchases", inventory::store_purchase);
        auth_routes.get("/inventory/purchases/{purchase_order}", inventory::show_purchase);
        auth_routes.get("/inventory/purchases/{purchase_order}/edit", inventory::edit_purchase);
        auth_routes.post(
            "/inventory/purchases/{purchase_order}/update",
            inventory::update_purchase,
        );
        auth_routes.post("/inventory/purchases/{purchase_order}/order", inventory::order_purchase);
        auth_routes.post(
            "/inventory/purchases/{purchase_order}/receive",
            inventory::receive_purchase,
        );
        auth_routes.post(
            "/inventory/purchases/{purchase_order}/cancel",
            inventory::cancel_purchase,
        );
        auth_routes.get("/inventory/receipts", inventory::receipts);
        auth_routes.get("/inventory/receipts/create", inventory::create_receipt);
        auth_routes.post("/inventory/receipts", inventory::store_receipt);
        auth_routes.get("/inventory/receipts/{receipt}", inventory::show_receipt);
        auth_routes.post("/inventory/receipts/{receipt}/approve", inventory::approve_receipt);
        auth_routes.post("/inventory/receipts/{receipt}/reject", inventory::reject_receipt);
        auth_routes.get("/inventory/mutations", inventory::mutations);
        auth_routes.get("/inventory/transfers/create", inventory::create_transfer);
        auth_routes.post("/inventory/transfers", inventory::store_transfer);
        auth_routes.get("/inventory/transfers/{stock_transfer}", inventory::show_transfer);
        auth_routes.post(
            "/inventory/transfers/{stock_transfer}/approve",
            inventory::approve_transfer,
        );
        auth_routes.post(
            "/inventory/transfers/{stock_transfer}/dispatch",
            inventory::dispatch_transfer,
        );
        auth_routes.post(
            "/inventory/transfers/{stock_transfer}/receive",
            inventory::receive_transfer,
        );
        auth_routes.get("/inventory/opnames", inventory::opnames);
        auth_routes.get("/inventory/opnames/create", inventory::create_opname);
        auth_routes.post("/inventory/opnames", inventory::store_opname);
        auth_routes.get("/inventory/opnames/{stock_opname}", inventory::show_opname);
        auth_routes.post("/inventory/opnames/{stock_opname}/approve", inventory::approve_opname);
        auth_routes.get("/inventory/stock-in", inventory::stock_in);
        auth_routes.get("/inventory/stock-in/create", inventory::create_stock_in);
        auth_routes.post("/inventory/stock-in", inventory::store_stock_in);
        auth_routes.get("/inventory/stock-out", inventory::stock_out);
        auth_routes.get("/inventory/stock-out/create", inventory::create_stock_out);
        auth_routes.post("/inventory/stock-out", inventory::store_stock_out);

        auth_routes.get("/hr/employees", hr::employees);
        auth_routes.get("/hr/employees/create", hr::create_employee);
        auth_routes.post("/hr/employees", hr::store_employee);
        auth_routes.get("/hr/employees/{employee}", hr::show_employee);
        auth_routes.get("/hr/employees/{employee}/edit", hr::edit_employee);
        auth_routes.post("/hr/employees/{employee}/update", hr::update_employee);
        auth_routes.post("/hr/employees/{employee}/toggle", hr::toggle_employee);
        auth_routes.get("/hr/roles", hr::roles);
        auth_routes.post("/hr/roles/users/{target_user}", hr::update_user_access_handler);
        auth_routes.get("/hr/schedules", hr::schedules);
        auth_routes.post("/hr/schedules", hr::store_schedule);
        auth_routes.post("/hr/schedules/{schedule}/toggle", hr::toggle_schedule);
        auth_routes.post("/hr/schedules/{schedule}/delete", hr::delete_schedule);
        auth_routes.get("/marketing/events", marketing::events);
        auth_routes.get("/marketing/events/create", marketing::create_event);
        auth_routes.post("/marketing/events", marketing::store_event);
        auth_routes.get("/marketing/events/{event}", marketing::show_event);
        auth_routes.get("/marketing/events/{event}/edit", marketing::edit_event);
        auth_routes.post("/marketing/events/{event}/update", marketing::update_event);
        auth_routes.post("/marketing/events/{event}/toggle", marketing::toggle_event);
        auth_routes.get("/marketing/event-discounts", marketing::event_discounts);
        auth_routes.post("/marketing/event-discounts", marketing::store_event_discount);
        auth_routes.post(
            "/marketing/event-discounts/{item}/delete",
            marketing::delete_event_discount,
        );
        auth_routes.get("/marketing/member-discounts", marketing::member_discounts);
        auth_routes.post("/marketing/member-discounts", marketing::store_member_discount);
        auth_routes.post(
            "/marketing/member-discounts/{discount}/toggle",
            marketing::toggle_member_discount_handler,
        );
        auth_routes.post(
            "/marketing/member-discounts/{discount}/delete",
            marketing::delete_member_discount_handler,
        );
        auth_routes.get("/ecommerce/allocations", ecommerce::allocations);
        auth_routes.post("/ecommerce/allocations", ecommerce::store_allocation);
        auth_routes.post(
            "/ecommerce/allocations/{allocation}/delete",
            ecommerce::delete_allocation,
        );
        auth_routes.get("/ecommerce/orders", ecommerce::orders);
        auth_routes.get("/ecommerce/orders/create", ecommerce::create_order);
        auth_routes.post("/ecommerce/orders", ecommerce::store_order);
        auth_routes.get("/ecommerce/orders/{order}", ecommerce::show_order);
        auth_routes.post("/ecommerce/orders/{order}/status", ecommerce::update_order_status);
        auth_routes.get("/ecommerce/cms", ecommerce::cms);
        auth_routes.post("/ecommerce/cms", ecommerce::store_cms);
        auth_routes.post("/ecommerce/cms/{content}/toggle", ecommerce::toggle_cms);
        auth_routes.post("/ecommerce/cms/{content}/delete", ecommerce::delete_cms);
        auth_routes.post("/reports/export-log", reports::record_export_handler);
        auth_routes.get("/reports/pharmacy-summary", reports::pharmacy_summary);
        auth_routes.get("/reports/pharmacy-detail", reports::pharmacy_detail);
        auth_routes.get("/reports/treatments", reports::treatments);
        auth_routes.get("/reports/treatments-detail", reports::treatments_detail);
        auth_routes.get("/reports/inventory", reports::inventory);
        auth_routes.get("/reports/mutations-detail", reports::mutations_detail);
        auth_routes.get("/reports/payroll", reports::payroll);
        auth_routes.get("/reports/attendance", reports::attendance);
        auth_routes.get("/reports/incomes", reports::incomes);
        auth_routes.get("/reports/transactions", reports::transactions);
        auth_routes.get("/reports/expenses", reports::expenses);
        auth_routes.get("/reports/cashier", reports::cashier);
        auth_routes.get("/reports/finance", reports::finance);
        auth_routes.get("/reports/visits", reports::visits);
        auth_routes.get("/branches", hr::branches);
        auth_routes.post("/branches", hr::store_branch);
        auth_routes.post("/branches/{branch}/toggle", hr::toggle_branch);
        auth_routes.get("/branches/permissions", hr::branch_permissions);
        auth_routes.post("/branches/permissions/toggle", hr::toggle_branch_permission);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
