# A-01 · Hasil pengujian lokal 15 Desember 2026

**Status siap diuji ulang oleh QA.** Perubahan masih di lokal. Verifikasi produksi menunggu rilis. Cakupan di bawah khusus untuk risiko notifikasi sukses palsu saat pengiriman gagal.

[Hasil lanjutan untuk 19 role dan matriks per aksi](04-uat-per-role-a01.md) tersedia terpisah.

## Hasil

| Pemeriksaan | Hasil dan batas bukti |
|---|---|
| Chrome, aplikasi lokal | 44 kombinasi layar dan aksi berhasil memunculkan pesan gagal saat POST dicegat dengan respons Inertia HTTP 500. Pengguna tetap pada layar asal. Lihat matriks di bawah. |
| Halaman | 68 halaman memberi 200 dalam pemindaian awal. Riwayat pasien memberi 404 saat kode pasien kosong, lalu merender `patients/VisitHistory` saat kode fixture disertakan. |
| Titik pengiriman Inertia | 100 lokasi pemanggilan POST diuji dengan 8 skenario per lokasi. Seluruh 800 pemeriksaan callback lulus. Pengujian terisolasi menggunakan router dari build aplikasi dan callback kegagalan dari kode sumber dengan pengganti fungsi tampilan lokal. Callback sukses memakai penghitung. |
| Pola URL | 86 pola URL POST dipanggil melalui router pada satu halaman uji, masing-masing 8 skenario. Seluruh 688 pemeriksaan lulus. Respons disimulasikan di browser. Jumlah ini tumpang tindih dengan uji callback dan tidak mengukur validitas input server. |
| Dua jalur POS terpisah | Fungsi penambahan tindakan ke invoice dan ekspor PDF diuji secara terisolasi dengan respons gagal, jaringan terputus, serta hasil tidak cocok atau job gagal. Keenam kasus menghasilkan error. |
| Konfigurasi printer POS | Chrome menolak penulisan ke localStorage dalam simulasi. Form tetap berisi input dan pesan gagal tampil. Setelah akses dipulihkan, data tersimpan dan pesan sukses tampil. |
| Server dan PostgreSQL 17 terisolasi | Login dan pendaftaran pasien sintetis berhasil. Tambah supplier serta pembuatan draft PO valid berhasil. Kode duplikat, supplier PO tidak tersedia dan produk PO tidak tersedia menghasilkan pesan validasi. Pemeriksaan jumlah baris supplier dan PO sesuai penyimpanan valid. |
| Regresi | 140 tes Rust lulus, 0 gagal dan 0 diabaikan. Typecheck, lint dan build frontend lulus. |

Delapan skenario meliputi HTTP 500 Inertia, komponen Error berstatus HTTP 200, HTTP 409, HTTP 422, HTML 500, kegagalan jaringan, validasi melalui props.errors dan kontrol sukses HTTP 200. Hanya kontrol sukses boleh memanggil onSuccess.

## Matriks interaksi di Chrome

Pengujian ini memakai akun seed dengan izin tambahan di database sementara. Setiap baris berikut lulus simulasi HTTP 500. Pengujian tidak mengeksekusi penulisan pada server untuk POST yang dicegat. ID data uji disamarkan.

| Layar | POST yang dipicu |
|---|---|
| `/branches` | `/branches` |
| `/branches` | `/branches/{id}/toggle` |
| `/branches/permissions` | `/branches/permissions/toggle` |
| `/clinical/queue` | `/registrations/{id}/call` |
| `/clinical/visits/{id}` | `/clinical/visits/{id}` |
| `/dashboard` | `/logout` |
| `/ecommerce/allocations` | `/ecommerce/allocations` |
| `/ecommerce/cms` | `/ecommerce/cms` |
| `/ecommerce/orders/create` | `/ecommerce/orders` |
| `/finance/deposits` | `/finance/deposits` |
| `/finance/expenses` | `/finance/expenses` |
| `/finance/incomes` | `/finance/incomes` |
| `/hr/employees/create` | `/hr/employees` |
| `/hr/roles` | `/hr/roles/users/{id}` |
| `/hr/schedules` | `/hr/schedules` |
| `/inventory/opnames/create` | `/inventory/opnames` |
| `/inventory/prices` | `/inventory/prices/{id}` |
| `/inventory/products/create` | `/inventory/products` |
| `/inventory/products/{id}/edit` | `/inventory/products/{id}/update` |
| `/inventory/purchases` | `/inventory/purchases/{id}/order` |
| `/inventory/purchases/create` | `/inventory/purchases` |
| `/inventory/purchases/{id}/edit` | `/inventory/purchases/{id}/update` |
| `/inventory/receipts/create` | `/inventory/receipts` |
| `/inventory/stock-in/create` | `/inventory/stock-in` |
| `/inventory/stock-out/create` | `/inventory/stock-out` |
| `/inventory/suppliers/create` | `/inventory/suppliers` |
| `/inventory/suppliers/{id}/edit` | `/inventory/suppliers/{id}/update` |
| `/inventory/transfers/create` | `/inventory/transfers` |
| `/login` | `/login` |
| `/marketing/events/create` | `/marketing/events` |
| `/marketing/member-discounts` | `/marketing/member-discounts` |
| `/marketing/member-discounts` | `/marketing/member-discounts/{id}/delete` |
| `/marketing/member-discounts` | `/marketing/member-discounts/{id}/toggle` |
| `/patients` | `/patients` |
| `/patients` | `/patients/{id}/membership` |
| `/patients/membership` | `/patients/{id}/membership` |
| `/pharmacy/direct-sales` | `/pharmacy/direct-sales` |
| `/pharmacy/direct-sales/create` | `/pharmacy/direct-sales` |
| `/pos` | `/pos/sessions/open` |
| `/registrations` | `/registrations` |
| `/registrations` | `/registrations/duty-sessions` |
| `/registrations` | `/registrations/{id}/call` |
| `/registrations/bookings` | `/registrations/bookings` |
| `/treatments/master` | `/treatments/master` |

## Inventaris pengiriman dan cakupan callback

Daftar ini mencakup pemanggilan POST dari halaman dan komponen bersama. Kolom uji menunjukkan pengujian terisolasi. Sebagian operasi muncul di beberapa layar. `postUrl` dipakai untuk deposit, sedangkan `basePath` dipakai untuk stok masuk dan keluar.

| Lokasi di resources/js | Tujuan dari kode | Uji |
|---|---|---|
| [components/layout/topbar.tsx L47](../../../resources/js/components/layout/topbar.tsx#L47) | `/logout` | Callback Inertia |
| [components/shared/branch-selector.tsx L20](../../../resources/js/components/shared/branch-selector.tsx#L20) | `/branch-switch` | Callback Inertia |
| [components/shared/deposit-transaction-modal.tsx L100](../../../resources/js/components/shared/deposit-transaction-modal.tsx#L100) | `postUrl` | Callback Inertia |
| [pages/auth/Login.tsx L28](../../../resources/js/pages/auth/Login.tsx#L28) | `/login` | Callback Inertia |
| [pages/branches/Index.tsx L40](../../../resources/js/pages/branches/Index.tsx#L40) | `/branches` | Callback Inertia |
| [pages/branches/Index.tsx L90](../../../resources/js/pages/branches/Index.tsx#L90) | `/branches/${r.id}/toggle` | Callback Inertia |
| [pages/branches/Permissions.tsx L38](../../../resources/js/pages/branches/Permissions.tsx#L38) | `/branches/permissions/toggle` | Callback Inertia |
| [pages/clinical/Examine.tsx L498](../../../resources/js/pages/clinical/Examine.tsx#L498) | `/clinical/visits/${visit.id}` | Callback Inertia |
| [pages/clinical/Examine.tsx L614](../../../resources/js/pages/clinical/Examine.tsx#L614) | `/clinical/visits/${visit.id}/photos` | Callback Inertia |
| [pages/clinical/Examine.tsx L636](../../../resources/js/pages/clinical/Examine.tsx#L636) | `/clinical/visits/${visit.id}/photos/delete` | Callback Inertia |
| [pages/clinical/Examine.tsx L653](../../../resources/js/pages/clinical/Examine.tsx#L653) | `/clinical/visits/${visit.id}/addendum` | Callback Inertia |
| [pages/clinical/Queue.tsx L361](../../../resources/js/pages/clinical/Queue.tsx#L361) | `/registrations/${r.id}/call` | Callback Inertia |
| [pages/ecommerce/Allocations.tsx L81](../../../resources/js/pages/ecommerce/Allocations.tsx#L81) | `/ecommerce/allocations` | Callback Inertia |
| [pages/ecommerce/Allocations.tsx L141](../../../resources/js/pages/ecommerce/Allocations.tsx#L141) | `/ecommerce/allocations/${r.id}/delete` | Callback Inertia |
| [pages/ecommerce/Cms.tsx L54](../../../resources/js/pages/ecommerce/Cms.tsx#L54) | `/ecommerce/cms` | Callback Inertia |
| [pages/ecommerce/Cms.tsx L135](../../../resources/js/pages/ecommerce/Cms.tsx#L135) | `/ecommerce/cms/${r.id}/toggle` | Callback Inertia |
| [pages/ecommerce/Cms.tsx L143](../../../resources/js/pages/ecommerce/Cms.tsx#L143) | `/ecommerce/cms/${r.id}/delete` | Callback Inertia |
| [pages/ecommerce/OrderCreate.tsx L35](../../../resources/js/pages/ecommerce/OrderCreate.tsx#L35) | `/ecommerce/orders` | Callback Inertia |
| [pages/ecommerce/OrderDetail.tsx L56](../../../resources/js/pages/ecommerce/OrderDetail.tsx#L56) | `/ecommerce/orders/${order.id}/status` | Callback Inertia |
| [pages/finance/Expenses.tsx L80](../../../resources/js/pages/finance/Expenses.tsx#L80) | `/finance/expenses` | Callback Inertia |
| [pages/finance/Expenses.tsx L103](../../../resources/js/pages/finance/Expenses.tsx#L103) | `/finance/expenses/${id}/${action}` | Callback Inertia |
| [pages/finance/Incomes.tsx L76](../../../resources/js/pages/finance/Incomes.tsx#L76) | `/finance/incomes` | Callback Inertia |
| [pages/hr/EmployeeCreate.tsx L52](../../../resources/js/pages/hr/EmployeeCreate.tsx#L52) | `/hr/employees` | Callback Inertia |
| [pages/hr/EmployeeDetail.tsx L29](../../../resources/js/pages/hr/EmployeeDetail.tsx#L29) | `/hr/employees/${employee.id}/toggle` | Callback Inertia |
| [pages/hr/EmployeeEdit.tsx L62](../../../resources/js/pages/hr/EmployeeEdit.tsx#L62) | `/hr/employees/${employee.id}/update` | Callback Inertia |
| [pages/hr/Employees.tsx L84](../../../resources/js/pages/hr/Employees.tsx#L84) | `/hr/employees/${emp.id}/toggle` | Callback Inertia |
| [pages/hr/Roles.tsx L71](../../../resources/js/pages/hr/Roles.tsx#L71) | `/hr/roles/users/${editingUser.id}` | Callback Inertia |
| [pages/hr/Schedules.tsx L82](../../../resources/js/pages/hr/Schedules.tsx#L82) | `/hr/schedules` | Callback Inertia |
| [pages/hr/Schedules.tsx L138](../../../resources/js/pages/hr/Schedules.tsx#L138) | `/hr/schedules/${r.id}/toggle` | Callback Inertia |
| [pages/hr/Schedules.tsx L146](../../../resources/js/pages/hr/Schedules.tsx#L146) | `/hr/schedules/${r.id}/delete` | Callback Inertia |
| [pages/inventory/Mutations.tsx L62](../../../resources/js/pages/inventory/Mutations.tsx#L62) | `/inventory/transfers` | Callback Inertia |
| [pages/inventory/Mutations.tsx L130](../../../resources/js/pages/inventory/Mutations.tsx#L130) | `/inventory/transfers/${r.id}/dispatch` | Callback Inertia |
| [pages/inventory/Mutations.tsx L137](../../../resources/js/pages/inventory/Mutations.tsx#L137) | `/inventory/transfers/${r.id}/receive` | Callback Inertia |
| [pages/inventory/OpnameCreate.tsx L43](../../../resources/js/pages/inventory/OpnameCreate.tsx#L43) | `/inventory/opnames` | Callback Inertia |
| [pages/inventory/OpnameDetail.tsx L83](../../../resources/js/pages/inventory/OpnameDetail.tsx#L83) | `/inventory/opnames/${opname.id}/approve` | Callback Inertia |
| [pages/inventory/Opnames.tsx L64](../../../resources/js/pages/inventory/Opnames.tsx#L64) | `/inventory/opnames` | Callback Inertia |
| [pages/inventory/Opnames.tsx L143](../../../resources/js/pages/inventory/Opnames.tsx#L143) | `/inventory/opnames/${r.id}/approve` | Callback Inertia |
| [pages/inventory/Prices.tsx L46](../../../resources/js/pages/inventory/Prices.tsx#L46) | `/inventory/prices/${id}` | Callback Inertia |
| [pages/inventory/ProductCreate.tsx L35](../../../resources/js/pages/inventory/ProductCreate.tsx#L35) | `/inventory/products` | Callback Inertia |
| [pages/inventory/ProductEdit.tsx L45](../../../resources/js/pages/inventory/ProductEdit.tsx#L45) | `/inventory/products/${product.id}/update` | Callback Inertia |
| [pages/inventory/PurchaseCreate.tsx L93](../../../resources/js/pages/inventory/PurchaseCreate.tsx#L93) | `/inventory/purchases` | Callback Inertia |
| [pages/inventory/PurchaseDetail.tsx L70](../../../resources/js/pages/inventory/PurchaseDetail.tsx#L70) | `/inventory/purchases/${purchase.id}/order` | Callback Inertia |
| [pages/inventory/PurchaseDetail.tsx L83](../../../resources/js/pages/inventory/PurchaseDetail.tsx#L83) | `/inventory/purchases/${purchase.id}/cancel` | Callback Inertia |
| [pages/inventory/PurchaseEdit.tsx L105](../../../resources/js/pages/inventory/PurchaseEdit.tsx#L105) | `/inventory/purchases/${purchase.id}/update` | Callback Inertia |
| [pages/inventory/Purchases.tsx L62](../../../resources/js/pages/inventory/Purchases.tsx#L62) | `/inventory/purchases/${id}/order` | Callback Inertia |
| [pages/inventory/ReceiptCreate.tsx L54](../../../resources/js/pages/inventory/ReceiptCreate.tsx#L54) | `/inventory/receipts` | Callback Inertia |
| [pages/inventory/ReceiptDetail.tsx L71](../../../resources/js/pages/inventory/ReceiptDetail.tsx#L71) | `/inventory/receipts/${receipt.id}/approve` | Callback Inertia |
| [pages/inventory/ReceiptDetail.tsx L84](../../../resources/js/pages/inventory/ReceiptDetail.tsx#L84) | `/inventory/receipts/${receipt.id}/reject` | Callback Inertia |
| [pages/inventory/Receipts.tsx L99](../../../resources/js/pages/inventory/Receipts.tsx#L99) | `/inventory/receipts/${r.id}/approve` | Callback Inertia |
| [pages/inventory/StockAdjustmentCreate.tsx L34](../../../resources/js/pages/inventory/StockAdjustmentCreate.tsx#L34) | `basePath` | Callback Inertia |
| [pages/inventory/Stocks.tsx L190](../../../resources/js/pages/inventory/Stocks.tsx#L190) | `/inventory/purchases` | Callback Inertia |
| [pages/inventory/Stocks.tsx L224](../../../resources/js/pages/inventory/Stocks.tsx#L224) | `/inventory/products` | Callback Inertia |
| [pages/inventory/Stocks.tsx L258](../../../resources/js/pages/inventory/Stocks.tsx#L258) | `/inventory/suppliers` | Callback Inertia |
| [pages/inventory/SupplierCreate.tsx L26](../../../resources/js/pages/inventory/SupplierCreate.tsx#L26) | `/inventory/suppliers` | Callback Inertia |
| [pages/inventory/SupplierEdit.tsx L33](../../../resources/js/pages/inventory/SupplierEdit.tsx#L33) | `/inventory/suppliers/${supplier.id}/update` | Callback Inertia |
| [pages/inventory/TransferCreate.tsx L41](../../../resources/js/pages/inventory/TransferCreate.tsx#L41) | `/inventory/transfers` | Callback Inertia |
| [pages/inventory/TransferDetail.tsx L60](../../../resources/js/pages/inventory/TransferDetail.tsx#L60) | `/inventory/transfers/${transfer.id}/approve` | Callback Inertia |
| [pages/inventory/TransferDetail.tsx L67](../../../resources/js/pages/inventory/TransferDetail.tsx#L67) | `/inventory/transfers/${transfer.id}/dispatch` | Callback Inertia |
| [pages/inventory/TransferDetail.tsx L74](../../../resources/js/pages/inventory/TransferDetail.tsx#L74) | `/inventory/transfers/${transfer.id}/receive` | Callback Inertia |
| [pages/marketing/EventCreate.tsx L24](../../../resources/js/pages/marketing/EventCreate.tsx#L24) | `/marketing/events` | Callback Inertia |
| [pages/marketing/EventDetail.tsx L65](../../../resources/js/pages/marketing/EventDetail.tsx#L65) | `/marketing/event-discounts` | Callback Inertia |
| [pages/marketing/EventDetail.tsx L124](../../../resources/js/pages/marketing/EventDetail.tsx#L124) | `/marketing/event-discounts/${r.id}/delete` | Callback Inertia |
| [pages/marketing/EventDiscounts.tsx L73](../../../resources/js/pages/marketing/EventDiscounts.tsx#L73) | `/marketing/event-discounts` | Callback Inertia |
| [pages/marketing/EventDiscounts.tsx L138](../../../resources/js/pages/marketing/EventDiscounts.tsx#L138) | `/marketing/event-discounts/${r.id}/delete` | Callback Inertia |
| [pages/marketing/EventEdit.tsx L33](../../../resources/js/pages/marketing/EventEdit.tsx#L33) | `/marketing/events/${promotion.id}/update` | Callback Inertia |
| [pages/marketing/Events.tsx L110](../../../resources/js/pages/marketing/Events.tsx#L110) | `/marketing/events/${r.id}/toggle` | Callback Inertia |
| [pages/marketing/MemberDiscounts.tsx L52](../../../resources/js/pages/marketing/MemberDiscounts.tsx#L52) | `/marketing/member-discounts` | Callback Inertia |
| [pages/marketing/MemberDiscounts.tsx L127](../../../resources/js/pages/marketing/MemberDiscounts.tsx#L127) | `/marketing/member-discounts/${r.id}/toggle` | Callback Inertia |
| [pages/marketing/MemberDiscounts.tsx L137](../../../resources/js/pages/marketing/MemberDiscounts.tsx#L137) | `/marketing/member-discounts/${r.id}/delete` | Callback Inertia |
| [pages/patients/Index.tsx L163](../../../resources/js/pages/patients/Index.tsx#L163) | `/patients` | Callback Inertia |
| [pages/patients/Index.tsx L191](../../../resources/js/pages/patients/Index.tsx#L191) | `/patients/${editingMember.id}/membership` | Callback Inertia |
| [pages/patients/Membership.tsx L114](../../../resources/js/pages/patients/Membership.tsx#L114) | `/patients/${editingMember.id}/membership` | Callback Inertia |
| [pages/pharmacy/DirectSaleCreate.tsx L129](../../../resources/js/pages/pharmacy/DirectSaleCreate.tsx#L129) | `/pharmacy/direct-sales` | Callback Inertia |
| [pages/pharmacy/DirectSales.tsx L157](../../../resources/js/pages/pharmacy/DirectSales.tsx#L157) | `/pharmacy/direct-sales` | Callback Inertia |
| [pages/pharmacy/Handovers.tsx L72](../../../resources/js/pages/pharmacy/Handovers.tsx#L72) | `/pharmacy/orders/${handoverTarget.id}/handover` | Callback Inertia |
| [pages/pharmacy/components/CompoundFulfillmentForm.tsx L81](../../../resources/js/pages/pharmacy/components/CompoundFulfillmentForm.tsx#L81) | `/pharmacy/orders/${orderId}/compound` | Callback Inertia |
| [pages/pharmacy/components/OrderDetailView.tsx L57](../../../resources/js/pages/pharmacy/components/OrderDetailView.tsx#L57) | `/pharmacy/orders/${order.id}/handover` | Callback Inertia |
| [pages/pharmacy/components/OrderDetailView.tsx L224](../../../resources/js/pages/pharmacy/components/OrderDetailView.tsx#L224) | `/pharmacy/orders/${order.id}/ingredient-approval` | Callback Inertia |
| [pages/pharmacy/components/OrderEditView.tsx L111](../../../resources/js/pages/pharmacy/components/OrderEditView.tsx#L111) | `/pharmacy/orders/${order.id}/update` | Callback Inertia |
| [pages/pos/Refunds.tsx L75](../../../resources/js/pages/pos/Refunds.tsx#L75) | `/pos/refunds` | Callback Inertia |
| [pages/pos/Refunds.tsx L96](../../../resources/js/pages/pos/Refunds.tsx#L96) | `/pos/refunds/${refund.id}/approve` | Callback Inertia |
| [pages/pos/components/AddInvoiceProduct.tsx L31](../../../resources/js/pages/pos/components/AddInvoiceProduct.tsx#L31) | `/pos/invoices/${invoiceId}/items` | Callback Inertia |
| [pages/pos/components/CashierTerminalPanel.tsx L142](../../../resources/js/pages/pos/components/CashierTerminalPanel.tsx#L142) | `/pos/invoices/${selected.id}/visit-treatments` | Fungsi POS |
| [pages/pos/components/CashierTerminalPanel.tsx L258](../../../resources/js/pages/pos/components/CashierTerminalPanel.tsx#L258) | `/pos/invoices/${selected.id}/pay` | Callback Inertia |
| [pages/pos/components/CashierTerminalPanel.tsx L352](../../../resources/js/pages/pos/components/CashierTerminalPanel.tsx#L352) | `/pos/invoices/${selected.id}/pay` | Callback Inertia |
| [pages/pos/components/CashierTerminalPanel.tsx L399](../../../resources/js/pages/pos/components/CashierTerminalPanel.tsx#L399) | `/pos/invoices/${selected.id}/pay` | Callback Inertia |
| [pages/pos/components/CashierTerminalPanel.tsx L1469](../../../resources/js/pages/pos/components/CashierTerminalPanel.tsx#L1469) | `/pos/invoices/${selected.id}/void` | Callback Inertia |
| [pages/pos/components/PosInvoiceEditorModal.tsx L147](../../../resources/js/pages/pos/components/PosInvoiceEditorModal.tsx#L147) | `/pos/invoices` | Callback Inertia |
| [pages/pos/components/PosSessionModals.tsx L29](../../../resources/js/pages/pos/components/PosSessionModals.tsx#L29) | `/pos/sessions/open` | Callback Inertia |
| [pages/pos/components/PosSessionModals.tsx L113](../../../resources/js/pages/pos/components/PosSessionModals.tsx#L113) | `/pos/sessions/${session.id}/close` | Callback Inertia |
| [pages/pos/components/StartMenu.tsx L359](../../../resources/js/pages/pos/components/StartMenu.tsx#L359) | `/logout` | Callback Inertia |
| [pages/registrations/Bookings.tsx L149](../../../resources/js/pages/registrations/Bookings.tsx#L149) | `/registrations/bookings` | Callback Inertia |
| [pages/registrations/Bookings.tsx L163](../../../resources/js/pages/registrations/Bookings.tsx#L163) | `/registrations/bookings/${booking.id}/check-in` | Callback Inertia |
| [pages/registrations/Bookings.tsx L183](../../../resources/js/pages/registrations/Bookings.tsx#L183) | `/registrations/bookings/${target.id}/cancel` | Callback Inertia |
| [pages/registrations/Index.tsx L202](../../../resources/js/pages/registrations/Index.tsx#L202) | `/registrations` | Callback Inertia |
| [pages/registrations/Index.tsx L216](../../../resources/js/pages/registrations/Index.tsx#L216) | `/registrations/duty-sessions` | Callback Inertia |
| [pages/registrations/Index.tsx L229](../../../resources/js/pages/registrations/Index.tsx#L229) | `/registrations/${visit.id}/call` | Callback Inertia |
| [pages/reports/components/ReportToolbar.tsx L84](../../../resources/js/pages/reports/components/ReportToolbar.tsx#L84) | `/reports/export-log` | Callback Inertia |
| [pages/treatments/Index.tsx L105](../../../resources/js/pages/treatments/Index.tsx#L105) | `/treatments/orders/${startTarget.id}/start` | Callback Inertia |
| [pages/treatments/Index.tsx L119](../../../resources/js/pages/treatments/Index.tsx#L119) | `/treatments/orders/${completeTarget.id}/complete` | Callback Inertia |
| [pages/treatments/Master.tsx L86](../../../resources/js/pages/treatments/Master.tsx#L86) | `/treatments/master` | Callback Inertia |

## Sisa verifikasi

- UAT langsung di setiap layar masih parsial. Prioritaskan kasus yang membutuhkan dokumen berstatus khusus, termasuk resep/racikan, foto dan addendum, pelaksanaan tindakan, invoice gabungan, split payment, refund, penerimaan parsial, dan penyelesaian mutasi. Periksa error, isian form, tombol coba ulang, serta status transaksi setelah refresh.
- Pengujian lanjutan mencakup 19 role asli di cabang 01 dan penolakan akses ke cabang 02. Alur operasional dengan akun yang sah di beberapa cabang masih perlu diuji.
- Setelah rilis, cocokkan versi yang aktif, pastikan aset frontend baru dimuat, dan periksa halaman publik. Gunakan lingkungan uji yang diizinkan untuk pengujian kegagalan serta pencatatan transaksi. Tanggal penutupan menunggu penerimaan QA.
