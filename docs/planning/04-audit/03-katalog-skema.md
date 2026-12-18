# Katalog skema PostgreSQL

Katalog diambil dari PostgreSQL 17 setelah 68 migrasi dijalankan pada database baru. Skema `public` memiliki 87 tabel, 901 kolom, 300 constraint dan 334 indeks termasuk indeks PK, unik, dan parsial.

Kolom bertanda `?` menerima nilai NULL. Kolom timestamp standar `created_at` dan `updated_at` dipadatkan menjadi `timestamps` jika kedua kolom tersedia dan wajib diisi. Definisi relasi, constraint, dan indeks berasal dari katalog PostgreSQL. Indeks unik di luar constraint ditampilkan bersama predicate-nya jika ada. Jumlah indeks reguler mencakup indeks FK dan indeks untuk kebutuhan query.

[Interpretasi dan alur data](02-alur-data.md) · [Inventaris rute](04-katalog-rute.md)

## Organisasi, akun, akses dan audit

### `companies`

- Kolom · `id uuid`, `code character varying(32)`, `name character varying(255)`, `logo_path? character varying(255)`, `small_logo_path? character varying(255)`, `address? text`, `phone? character varying(64)`, `email? character varying(255)`, `is_active boolean`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Constraint unik · `UNIQUE (code)`.
- Indeks unik · `btree (code)`, `btree (id)`.
- Jumlah indeks · 2.

### `branches`

- Kolom · `id uuid`, `company_id uuid`, `code character varying(16)`, `name character varying(255)`, `office_type character varying(32)`, `address? text`, `phone? character varying(64)`, `email? character varying(255)`, `timezone character varying(64)`, `is_active boolean`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 3.

### `warehouses`

- Kolom · `id uuid`, `company_id uuid`, `branch_id? uuid`, `code character varying(32)`, `name character varying(255)`, `warehouse_type character varying(32)`, `is_active boolean`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 3.

### `departments`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `is_active boolean`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, name)`.
- Indeks unik · `btree (company_id, name)`, `btree (id)`.
- Jumlah indeks · 2.

### `positions`

- Kolom · `id uuid`, `company_id uuid`, `department_id uuid`, `name character varying(255)`, `is_active boolean`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (department_id) REFERENCES departments(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (department_id, name)`.
- Indeks unik · `btree (department_id, name)`, `btree (id)`.
- Jumlah indeks · 2.

### `users`

- Kolom · `id uuid`, `company_id? uuid`, `default_branch_id? uuid`, `name character varying(255)`, `username character varying(64)`, `email character varying(255)`, `email_verified_at? timestamp(6) without time zone`, `password character varying(255)`, `is_active boolean`, `last_login_at? timestamp(6) without time zone`, `remember_token? character varying(100)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Constraint unik · `UNIQUE (email)`, `UNIQUE (username)`.
- Indeks unik · `btree (email)`, `btree (id)`, `btree (username)`.
- Jumlah indeks · 5.

### `roles`

- Kolom · `id uuid`, `company_id uuid`, `code character varying(64)`, `name character varying(255)`, `description? text`, `is_system boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 2.

### `permissions`

- Kolom · `id uuid`, `code character varying(128)`, `module character varying(64)`, `description? text`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Constraint unik · `UNIQUE (code)`.
- Indeks unik · `btree (code)`, `btree (id)`.
- Jumlah indeks · 3.

### `role_permissions`

- Kolom · `id uuid`, `role_id uuid`, `permission_id uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (permission_id) REFERENCES permissions(id) ON DELETE CASCADE`, `FOREIGN KEY (role_id) REFERENCES roles(id) ON DELETE CASCADE`.
- Constraint unik · `UNIQUE (role_id, permission_id)`.
- Indeks unik · `btree (id)`, `btree (role_id, permission_id)`.
- Jumlah indeks · 3.

### `user_roles`

- Kolom · `id uuid`, `user_id uuid`, `role_id uuid`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (role_id) REFERENCES roles(id) ON DELETE CASCADE`, `FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE`.
- Constraint unik · `UNIQUE (user_id, role_id)`.
- Indeks unik · `btree (id)`, `btree (user_id, role_id)`.
- Jumlah indeks · 4.

### `user_branches`

- Kolom · `id uuid`, `user_id uuid`, `branch_id uuid`, `is_default boolean`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE`.
- Constraint unik · `UNIQUE (user_id, branch_id)`.
- Indeks unik · `btree (id)`, `btree (user_id, branch_id)`.
- Jumlah indeks · 4.

### `audit_logs`

- Kolom · `id uuid`, `company_id? uuid`, `branch_id? uuid`, `actor_id? uuid`, `action character varying(128)`, `resource_type character varying(128)`, `resource_id? uuid`, `request_id? character varying(64)`, `before_data? json`, `after_data? json`, `ip_address? character varying(45)`, `user_agent? text`, `reason? text`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 5.

### `document_sequences`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `doc_type character varying(16)`, `year integer`, `month integer`, `last_number bigint`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (branch_id, doc_type, year, month)`.
- Indeks unik · `btree (branch_id, doc_type, year, month)`, `btree (id)`.
- Jumlah indeks · 2.

## Pasien, booking dan pemeriksaan

### `patients`

- Kolom · `id uuid`, `company_id uuid`, `origin_branch_id uuid`, `patient_code character varying(32)`, `name character varying(255)`, `birth_date? date`, `gender? character varying(16)`, `phone? character varying(64)`, `email? character varying(255)`, `membership_id? uuid`, `guardian_name? character varying(255)`, `guardian_phone? character varying(64)`, `last_visit_at? timestamp(6) without time zone`, `total_visits integer`, `created_by? uuid`, `updated_by? uuid`, `deleted_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`, `member_position character varying(32)`, `referred_by_patient_id? uuid`, `reward_balance numeric(15,2)`, `marital_status? character varying(32)`, `nik? character varying(32)`, `address? text`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (membership_id) REFERENCES memberships(id) ON DELETE SET NULL`, `FOREIGN KEY (origin_branch_id) REFERENCES branches(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (patient_code)`.
- Indeks unik · `btree (patient_code)`, `btree (id)`.
- Jumlah indeks · 10.

### `memberships`

- Kolom · `id uuid`, `company_id uuid`, `code character varying(32)`, `name character varying(255)`, `discount_percent numeric(5,2)`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 2.

### `member_reward_ledger`

- Kolom · `id uuid`, `patient_id uuid`, `source_invoice_id? uuid`, `entry_type character varying(24)`, `amount numeric(15,2)`, `balance_after numeric(15,2)`, `notes? text`, `created_by? uuid`, `created_at timestamp(6) without time zone`, `source_payment_id? uuid`, `source_refund_id? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (source_payment_id) REFERENCES payments(id) ON DELETE RESTRICT`, `FOREIGN KEY (source_refund_id) REFERENCES refunds(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`, `btree (source_payment_id) WHERE (source_payment_id IS NOT NULL)`, `btree (source_refund_id) WHERE (source_refund_id IS NOT NULL)`.
- Jumlah indeks · 6.

### `patient_allergies`

- Kolom · `id uuid`, `patient_id uuid`, `allergen character varying(255)`, `severity character varying(32)`, `notes? text`, `recorded_by? uuid`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE CASCADE`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `appointments`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `patient_id uuid`, `consultant_id? uuid`, `purpose character varying(32)`, `source character varying(32)`, `scheduled_at timestamp(6) without time zone`, `status character varying(32)`, `notes? text`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (consultant_id) REFERENCES users(id) ON DELETE SET NULL`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 7.

### `visits`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `patient_id uuid`, `appointment_id? uuid`, `visit_number character varying(64)`, `purpose character varying(32)`, `source character varying(32)`, `consultant_id? uuid`, `queue_number integer`, `status character varying(32)`, `registered_by? uuid`, `checked_in_at timestamp(6) without time zone`, `completed_at? timestamp(6) without time zone`, `cancel_reason? text`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `poli_name? character varying(100)`, `called_at? timestamp with time zone`, `business_date? date`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (appointment_id) REFERENCES appointments(id) ON DELETE SET NULL`, `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (consultant_id) REFERENCES users(id) ON DELETE SET NULL`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (visit_number)`.
- Indeks unik · `btree (branch_id, COALESCE(poli_name, ''::character varying), business_date, queue_number) WHERE (business_date IS NOT NULL)`, `btree (id)`, `btree (visit_number)`.
- Jumlah indeks · 11.

### `visit_queue_counters`

- Kolom · `id uuid`, `branch_id uuid`, `poli_key character varying(100)`, `business_date date`, `last_number bigint`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (branch_id, poli_key, business_date)`.
- Indeks unik · `btree (branch_id, poli_key, business_date)`, `btree (id)`.
- Jumlah indeks · 2.

### `visit_planned_deposits`

- Kolom · `visit_id uuid`, `deposit_id uuid`, `created_at timestamp with time zone`, `planned_qty integer`.
- Kunci utama · `PRIMARY KEY (visit_id, deposit_id)`.
- Relasi FK · `FOREIGN KEY (deposit_id) REFERENCES deposits(id) ON DELETE CASCADE`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE CASCADE`.
- Indeks unik · `btree (visit_id, deposit_id)`.
- Jumlah indeks · 1.

### `doctor_schedules`

- Kolom · `id uuid`, `branch_id uuid`, `doctor_id uuid`, `poli_name character varying(100)`, `day_of_week integer`, `start_time character varying(10)`, `end_time character varying(10)`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 4.

### `doctor_duty_sessions`

- Kolom · `id uuid`, `branch_id uuid`, `doctor_id uuid`, `poli_name character varying(100)`, `duty_date date`, `session_type character varying(20)`, `status character varying(20)`, `created_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `medical_records`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `visit_id uuid`, `patient_id uuid`, `doctor_id uuid`, `subjective? text`, `objective? text`, `skin_condition? text`, `assessment_diagnosis? text`, `plan? text`, `status character varying(32)`, `finalized_at? timestamp(6) without time zone`, `finalized_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `chief_complaint? text`, `medical_history? text`, `blood_pressure? character varying(32)`, `heart_rate? integer`, `temperature_c? numeric(4,1)`, `weight_kg? numeric(5,2)`, `height_cm? numeric(5,2)`, `fitzpatrick_type? character varying(16)`, `skin_type? character varying(32)`, `skin_problems? text`, `icd10_code? character varying(32)`, `differential_diagnosis? text`, `contraindications? text`, `follow_up_date? date`, `clinical_notes? text`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (visit_id)`.
- Indeks unik · `btree (id)`, `btree (visit_id)`.
- Jumlah indeks · 6.

### `medical_record_photos`

- Kolom · `id uuid`, `medical_record_id uuid`, `patient_id uuid`, `photo_type character varying(16)`, `body_area? character varying(64)`, `image_url text`, `caption? text`, `taken_at timestamp(6) without time zone`, `created_by? uuid`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE SET NULL`, `FOREIGN KEY (medical_record_id) REFERENCES medical_records(id) ON DELETE CASCADE`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE CASCADE`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `medical_record_addenda`

- Kolom · `id uuid`, `medical_record_id uuid`, `doctor_id uuid`, `reason text`, `content text`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (medical_record_id) REFERENCES medical_records(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

## Tindakan, paket dan komisi

### `treatment_categories`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `group_name character varying(64)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, name)`.
- Indeks unik · `btree (company_id, name)`, `btree (id)`.
- Jumlah indeks · 2.

### `treatments`

- Kolom · `id uuid`, `company_id uuid`, `category_id? uuid`, `code character varying(64)`, `name character varying(255)`, `service_type character varying(32)`, `description? text`, `base_price numeric(15,2)`, `duration_minutes integer`, `requires_doctor boolean`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (category_id) REFERENCES treatment_categories(id) ON DELETE SET NULL`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 3.

### `treatment_orders`

- Kolom · `id uuid`, `branch_id uuid`, `visit_id uuid`, `patient_id uuid`, `doctor_id uuid`, `order_number character varying(64)`, `status character varying(32)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (order_number)`.
- Indeks unik · `btree (order_number)`, `btree (id)`.
- Jumlah indeks · 9.

### `treatment_order_items`

- Kolom · `id uuid`, `treatment_order_id uuid`, `treatment_id uuid`, `assigned_executor_id? uuid`, `qty integer`, `unit_price_snapshot numeric(15,2)`, `discount_amount numeric(15,2)`, `subtotal numeric(15,2)`, `instructions? text`, `status character varying(32)`, `started_at? timestamp(6) without time zone`, `completed_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (assigned_executor_id) REFERENCES users(id) ON DELETE SET NULL`, `FOREIGN KEY (treatment_id) REFERENCES treatments(id) ON DELETE RESTRICT`, `FOREIGN KEY (treatment_order_id) REFERENCES treatment_orders(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 4.

### `treatment_packages`

- Kolom · `id uuid`, `company_id uuid`, `code character varying(64)`, `name character varying(255)`, `treatment_id uuid`, `total_sessions integer`, `price numeric(15,2)`, `validity_days integer`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (treatment_id) REFERENCES treatments(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (code)`.
- Indeks unik · `btree (code)`, `btree (id)`.
- Jumlah indeks · 2.

### `patient_packages`

- Kolom · `id uuid`, `patient_id uuid`, `treatment_package_id uuid`, `branch_id uuid`, `invoice_id uuid`, `total_sessions integer`, `used_sessions integer`, `expires_at? timestamp(6) without time zone`, `status character varying(32)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (treatment_package_id) REFERENCES treatment_packages(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `package_usages`

- Kolom · `id uuid`, `patient_package_id uuid`, `treatment_order_item_id uuid`, `used_at timestamp(6) without time zone`, `recorded_by? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (patient_package_id) REFERENCES patient_packages(id) ON DELETE RESTRICT`, `FOREIGN KEY (treatment_order_item_id) REFERENCES treatment_order_items(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (treatment_order_item_id)`.
- Indeks unik · `btree (id)`, `btree (treatment_order_item_id)`.
- Jumlah indeks · 3.

### `commissions`

- Kolom · `id uuid`, `branch_id uuid`, `employee_user_id uuid`, `source_type character varying(32)`, `source_id uuid`, `reference_number character varying(64)`, `base_amount numeric(15,2)`, `commission_rate numeric(6,2)`, `commission_amount numeric(15,2)`, `status character varying(24)`, `notes? text`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (employee_user_id) REFERENCES users(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 5.

## Apotek, kasir, pembayaran dan saldo

### `prescriptions`

- Kolom · `id uuid`, `branch_id uuid`, `visit_id uuid`, `patient_id uuid`, `doctor_id uuid`, `prescription_number character varying(64)`, `status character varying(32)`, `notes? text`, `submitted_at timestamp(6) without time zone`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (doctor_id) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (prescription_number)`.
- Indeks unik · `btree (id)`, `btree (prescription_number)`.
- Jumlah indeks · 6.

### `prescription_items`

- Kolom · `id uuid`, `prescription_id uuid`, `product_id? uuid`, `product_name_snapshot character varying(255)`, `qty integer`, `dosage_instruction character varying(255)`, `notes? text`, `is_compounded boolean`, `racikan_group? character varying(32)`, `dosage_form? character varying(64)`, `dose_per_unit? character varying(64)`, `frequency? character varying(64)`, `route? character varying(32)`, `duration_days? integer`, `ingredients_json? jsonb`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (prescription_id) REFERENCES prescriptions(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `pharmacy_orders`

- Kolom · `id uuid`, `branch_id uuid`, `visit_id? uuid`, `prescription_id? uuid`, `patient_id? uuid`, `customer_name character varying(255)`, `customer_phone? character varying(64)`, `bill_number character varying(64)`, `sale_type character varying(32)`, `consultant_id? uuid`, `pharmacist_id uuid`, `subtotal numeric(15,2)`, `discount_total numeric(15,2)`, `grand_total numeric(15,2)`, `handover_status character varying(32)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `recommended_by_employee_id? uuid`, `prescription_verified_by? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (pharmacist_id) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (prescription_id) REFERENCES prescriptions(id) ON DELETE RESTRICT`, `FOREIGN KEY (prescription_verified_by) REFERENCES users(id)`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (bill_number)`.
- Indeks unik · `btree (bill_number)`, `btree (id)`.
- Jumlah indeks · 11.

### `pharmacy_order_items`

- Kolom · `id uuid`, `pharmacy_order_id uuid`, `product_id? uuid`, `product_name_snapshot character varying(255)`, `qty integer`, `unit_price_snapshot numeric(15,2)`, `discount_amount numeric(15,2)`, `subtotal numeric(15,2)`, `prescription_item_id? uuid`, `ingredient_plan? jsonb`, `ingredient_approved_by? uuid`, `preparation_details? jsonb`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (ingredient_approved_by) REFERENCES users(id)`, `FOREIGN KEY (pharmacy_order_id) REFERENCES pharmacy_orders(id) ON DELETE RESTRICT`, `FOREIGN KEY (prescription_item_id) REFERENCES prescription_items(id) ON DELETE SET NULL`.
- Indeks unik · `btree (id)`, `btree (pharmacy_order_id, prescription_item_id) WHERE (prescription_item_id IS NOT NULL)`.
- Jumlah indeks · 3.

### `handovers`

- Kolom · `id uuid`, `branch_id uuid`, `pharmacy_order_id uuid`, `invoice_id uuid`, `handed_over_by uuid`, `received_by_name? character varying(255)`, `handed_over_at timestamp(6) without time zone`, `notes? text`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (handed_over_by) REFERENCES users(id) ON DELETE RESTRICT`, `FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE RESTRICT`, `FOREIGN KEY (pharmacy_order_id) REFERENCES pharmacy_orders(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (pharmacy_order_id)`.
- Indeks unik · `btree (pharmacy_order_id)`, `btree (id)`.
- Jumlah indeks · 5.

### `cashier_sessions`

- Kolom · `id uuid`, `branch_id uuid`, `cashier_id uuid`, `opened_at timestamp(6) without time zone`, `opening_cash numeric(15,2)`, `closed_at? timestamp(6) without time zone`, `expected_cash? numeric(15,2)`, `actual_cash? numeric(15,2)`, `variance_amount? numeric(15,2)`, `variance_reason? text`, `status character varying(32)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (cashier_id) REFERENCES users(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 5.

### `invoices`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `patient_id? uuid`, `visit_id? uuid`, `invoice_number character varying(64)`, `subtotal numeric(15,2)`, `discount_total numeric(15,2)`, `tax_total numeric(15,2)`, `grand_total numeric(15,2)`, `paid_amount numeric(15,2)`, `status character varying(32)`, `issued_by? uuid`, `issued_at timestamp(6) without time zone`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `discount_reason? text`, `discount_approved_by? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (visit_id) REFERENCES visits(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (invoice_number)`.
- Indeks unik · `btree (invoice_number)`, `btree (id)`.
- Jumlah indeks · 16.

### `invoice_items`

- Kolom · `id uuid`, `invoice_id uuid`, `item_type character varying(32)`, `source_id uuid`, `description character varying(255)`, `qty integer`, `unit_price numeric(15,2)`, `discount_amount numeric(15,2)`, `line_total numeric(15,2)`, `promotion_item_id? uuid`, `promotion_name? character varying(255)`, `member_discount_id? uuid`, `base_discount_amount? numeric(15,2)`, `base_promotion_item_id? uuid`, `base_promotion_name? character varying(255)`, `billing_note? character varying(500)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (invoice_id, item_type, source_id)`, `btree (id)`.
- Jumlah indeks · 5.

### `payments`

- Kolom · `id uuid`, `branch_id uuid`, `cashier_session_id? uuid`, `patient_id? uuid`, `payment_number character varying(64)`, `payment_method character varying(32)`, `amount numeric(15,2)`, `cash_received? numeric(15,2)`, `change_amount numeric(15,2)`, `reference_no? character varying(128)`, `idempotency_key character varying(128)`, `status character varying(32)`, `paid_at timestamp(6) without time zone`, `processed_by uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `is_deposit_topup boolean`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (cashier_session_id) REFERENCES cashier_sessions(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`, `FOREIGN KEY (processed_by) REFERENCES users(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (idempotency_key)`, `UNIQUE (payment_number)`.
- Indeks unik · `btree (idempotency_key)`, `btree (payment_number)`, `btree (id)`.
- Jumlah indeks · 15.

### `payment_allocations`

- Kolom · `id uuid`, `payment_id uuid`, `invoice_id uuid`, `allocated_amount numeric(15,2)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE RESTRICT`, `FOREIGN KEY (payment_id) REFERENCES payments(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `deposits`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `patient_id uuid`, `service_type character varying(32)`, `label character varying(255)`, `balance numeric(15,2)`, `remaining_qty integer`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (patient_id) REFERENCES patients(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 4.

### `deposit_transactions`

- Kolom · `id uuid`, `deposit_id uuid`, `branch_id uuid`, `document_number character varying(64)`, `tx_type character varying(32)`, `amount numeric(15,2)`, `qty_delta integer`, `balance_after numeric(15,2)`, `payment_id? uuid`, `invoice_id? uuid`, `created_by? uuid`, `created_at timestamp(6) without time zone`, `refund_id? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (deposit_id) REFERENCES deposits(id) ON DELETE RESTRICT`, `FOREIGN KEY (refund_id) REFERENCES refunds(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (document_number)`.
- Indeks unik · `btree (document_number)`, `btree (payment_id) WHERE (((tx_type)::text = 'usage'::text) AND (invoice_id IS NOT NULL) AND (payment_id IS NOT NULL))`, `btree (id)`, `btree (refund_id) WHERE (refund_id IS NOT NULL)`.
- Jumlah indeks · 6.

### `refunds`

- Kolom · `id uuid`, `branch_id uuid`, `invoice_id uuid`, `payment_id uuid`, `refund_number character varying(64)`, `amount numeric(15,2)`, `reason text`, `status character varying(32)`, `requested_by uuid`, `approved_by? uuid`, `completed_at? timestamp(6) without time zone`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `payment_method character varying(32)`, `cashier_session_id? uuid`, `cashier_id? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE RESTRICT`, `FOREIGN KEY (payment_id) REFERENCES payments(id) ON DELETE RESTRICT`, `FOREIGN KEY (requested_by) REFERENCES users(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (refund_number)`.
- Indeks unik · `btree (id)`, `btree (refund_number)`.
- Jumlah indeks · 6.

## Produk, batch, pengadaan dan transfer

### `product_categories`

- Kolom · `id uuid`, `company_id uuid`, `prefix_code character varying(16)`, `name character varying(255)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, prefix_code)`.
- Indeks unik · `btree (company_id, prefix_code)`, `btree (id)`.
- Jumlah indeks · 2.

### `products`

- Kolom · `id uuid`, `company_id uuid`, `category_id? uuid`, `sku character varying(64)`, `name character varying(255)`, `unit character varying(32)`, `purchase_price numeric(15,2)`, `sell_price numeric(15,2)`, `min_stock integer`, `requires_prescription boolean`, `track_expiry boolean`, `photo_path? character varying(255)`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (category_id) REFERENCES product_categories(id) ON DELETE SET NULL`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, sku)`.
- Indeks unik · `btree (company_id, sku)`, `btree (id)`.
- Jumlah indeks · 3.

### `product_batches`

- Kolom · `id uuid`, `product_id uuid`, `batch_number character varying(64)`, `expired_date? date`, `cost_price numeric(15,2)`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (product_id, batch_number)`.
- Indeks unik · `btree (id)`, `btree (product_id, batch_number)`.
- Jumlah indeks · 3.

### `product_stocks`

- Kolom · `id uuid`, `warehouse_id uuid`, `product_id uuid`, `product_batch_id? uuid`, `on_hand_qty integer`, `reserved_qty integer`, `in_transit_qty integer`, `quarantined_qty integer`, `updated_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_batch_id) REFERENCES product_batches(id) ON DELETE RESTRICT`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (warehouse_id, product_id, product_batch_id)`.
- Indeks unik · `btree (id)`, `btree (warehouse_id, product_id, product_batch_id)`.
- Jumlah indeks · 5.

### `stock_reservations`

- Kolom · `id uuid`, `warehouse_id uuid`, `product_id uuid`, `product_batch_id? uuid`, `reference_type character varying(64)`, `reference_id uuid`, `qty integer`, `status character varying(32)`, `expires_at? timestamp(6) without time zone`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_batch_id) REFERENCES product_batches(id) ON DELETE RESTRICT`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `stock_movements`

- Kolom · `id uuid`, `warehouse_id uuid`, `product_id uuid`, `product_batch_id? uuid`, `movement_type character varying(32)`, `qty_delta integer`, `balance_after integer`, `document_number character varying(64)`, `reference_type? character varying(64)`, `reference_id? uuid`, `actor_id? uuid`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_batch_id) REFERENCES product_batches(id) ON DELETE RESTRICT`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (reference_type, reference_id, warehouse_id, product_id, COALESCE(product_batch_id, '00000000-0000-0000-0000-000000000000'::uuid))`, `btree (id)`.
- Jumlah indeks · 7.

### `suppliers`

- Kolom · `id uuid`, `company_id uuid`, `code character varying(64)`, `name character varying(255)`, `contact_name? character varying(255)`, `phone? character varying(64)`, `email? character varying(255)`, `address? text`, `payment_terms_days integer`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (company_id, code)`.
- Indeks unik · `btree (company_id, code)`, `btree (id)`.
- Jumlah indeks · 3.

### `purchase_orders`

- Kolom · `id uuid`, `company_id uuid`, `warehouse_id uuid`, `supplier_id uuid`, `po_number character varying(64)`, `status character varying(32)`, `total_amount numeric(15,2)`, `ordered_by? uuid`, `approved_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `subtotal numeric(15,2)`, `discount_type character varying(16)`, `discount_value numeric(15,2)`, `discount_amount numeric(15,2)`, `tax_percent numeric(5,2)`, `tax_amount numeric(15,2)`, `shipping_cost numeric(15,2)`, `payment_terms? character varying(64)`, `expected_date? date`, `notes? text`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (supplier_id) REFERENCES suppliers(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (po_number)`.
- Indeks unik · `btree (id)`, `btree (po_number)`.
- Jumlah indeks · 5.

### `purchase_order_items`

- Kolom · `id uuid`, `purchase_order_id uuid`, `product_id uuid`, `qty integer`, `unit_cost numeric(15,2)`, `subtotal numeric(15,2)`, `batch_number? character varying(64)`, `expired_date? date`, `discount_amount numeric(15,2)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders(id) ON DELETE CASCADE`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `goods_receipts`

- Kolom · `id uuid`, `purchase_order_id? uuid`, `warehouse_id uuid`, `supplier_id uuid`, `document_number character varying(64)`, `delivery_note_no? character varying(64)`, `received_by uuid`, `received_at timestamp(6) without time zone`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `status character varying(24)`, `approved_by? uuid`, `approved_at? timestamp with time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (purchase_order_id) REFERENCES purchase_orders(id) ON DELETE RESTRICT`, `FOREIGN KEY (supplier_id) REFERENCES suppliers(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (document_number)`.
- Indeks unik · `btree (document_number)`, `btree (id)`.
- Jumlah indeks · 6.

### `goods_receipt_items`

- Kolom · `id uuid`, `goods_receipt_id uuid`, `purchase_order_item_id uuid`, `product_id uuid`, `qty_ordered integer`, `qty_received integer`, `qty_damaged integer`, `batch_number? character varying(64)`, `expired_date? date`, `unit_cost numeric(15,2)`, `created_at timestamp with time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (goods_receipt_id) REFERENCES goods_receipts(id) ON DELETE CASCADE`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (purchase_order_item_id) REFERENCES purchase_order_items(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `stock_transfers`

- Kolom · `id uuid`, `source_warehouse_id uuid`, `destination_warehouse_id uuid`, `document_number character varying(64)`, `status character varying(32)`, `created_by uuid`, `approved_by? uuid`, `dispatched_by? uuid`, `received_by? uuid`, `dispatched_at? timestamp(6) without time zone`, `received_at? timestamp(6) without time zone`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (destination_warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`, `FOREIGN KEY (source_warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (document_number)`.
- Indeks unik · `btree (document_number)`, `btree (id)`.
- Jumlah indeks · 5.

### `stock_transfer_items`

- Kolom · `id uuid`, `stock_transfer_id uuid`, `product_id uuid`, `product_batch_id? uuid`, `qty_sent integer`, `qty_received integer`, `qty_damaged integer`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_batch_id) REFERENCES product_batches(id) ON DELETE RESTRICT`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (stock_transfer_id) REFERENCES stock_transfers(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `stock_opnames`

- Kolom · `id uuid`, `warehouse_id uuid`, `document_number character varying(64)`, `pic_name character varying(255)`, `status character varying(32)`, `created_by uuid`, `approved_by? uuid`, `notes? text`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (document_number)`.
- Indeks unik · `btree (document_number)`, `btree (id)`.
- Jumlah indeks · 4.

### `stock_opname_items`

- Kolom · `id uuid`, `stock_opname_id uuid`, `product_id uuid`, `system_qty integer`, `physical_qty integer`, `variance_qty integer`, `reason? text`, `product_batch_id? uuid`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (stock_opname_id) REFERENCES stock_opnames(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

## Pembukuan operasional dan laporan

### `income_categories`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 1.

### `incomes`

- Kolom · `id uuid`, `branch_id uuid`, `category_id? uuid`, `invoice_number character varying(64)`, `title character varying(255)`, `recorded_on date`, `amount numeric(15,2)`, `notes? text`, `created_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (category_id) REFERENCES income_categories(id) ON DELETE SET NULL`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 6.

### `expense_categories`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 1.

### `expenses`

- Kolom · `id uuid`, `branch_id uuid`, `category_id? uuid`, `invoice_number character varying(64)`, `title character varying(255)`, `recorded_on date`, `amount numeric(15,2)`, `status character varying(32)`, `created_by? uuid`, `approved_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (category_id) REFERENCES expense_categories(id) ON DELETE SET NULL`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 5.

### `report_daily_invoices`

- Kolom · `branch_id uuid`, `report_day date`, `shard smallint`, `tx_count bigint`, `grand_total numeric`, `paid_amount numeric`, `outstanding numeric`, `paid_count bigint`, `unpaid_count bigint`.
- Kunci utama · `PRIMARY KEY (branch_id, report_day, shard)`.
- Indeks unik · `btree (branch_id, report_day, shard)`.
- Jumlah indeks · 1.

### `report_daily_payments`

- Kolom · `branch_id uuid`, `report_day date`, `shard smallint`, `payment_method text`, `tx_count bigint`, `amount numeric`.
- Kunci utama · `PRIMARY KEY (branch_id, report_day, shard, payment_method)`.
- Indeks unik · `btree (branch_id, report_day, shard, payment_method)`.
- Jumlah indeks · 1.

### `export_requests`

- Kolom · `id uuid`, `company_id uuid`, `branch_id? uuid`, `user_id uuid`, `report_key character varying(64)`, `format character varying(16)`, `start_date? date`, `end_date? date`, `file_path character varying(255)`, `size_bytes bigint`, `status character varying(16)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE SET NULL`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

## SDM

### `employees`

- Kolom · `id uuid`, `company_id uuid`, `branch_id uuid`, `department_id? uuid`, `position_id? uuid`, `user_id? uuid`, `employee_code character varying(32)`, `name character varying(255)`, `phone? character varying(64)`, `email? character varying(255)`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`, `deleted_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (branch_id) REFERENCES branches(id) ON DELETE RESTRICT`, `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`, `FOREIGN KEY (department_id) REFERENCES departments(id) ON DELETE SET NULL`, `FOREIGN KEY (position_id) REFERENCES positions(id) ON DELETE SET NULL`, `FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE SET NULL`.
- Constraint unik · `UNIQUE (employee_code)`.
- Indeks unik · `btree (employee_code)`, `btree (id)`.
- Jumlah indeks · 7.

### `leave_types`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `annual_quota integer`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 1.

### `leave_requests`

- Kolom · `id uuid`, `employee_id uuid`, `leave_type_id uuid`, `start_date date`, `end_date date`, `reason? text`, `status character varying(32)`, `approved_by? uuid`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (employee_id) REFERENCES employees(id) ON DELETE RESTRICT`, `FOREIGN KEY (leave_type_id) REFERENCES leave_types(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

## Kampanye, aturan harga dan ecommerce

### `promotions`

- Kolom · `id uuid`, `company_id uuid`, `name character varying(255)`, `description? text`, `start_at timestamp(6) without time zone`, `end_at timestamp(6) without time zone`, `is_active boolean`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `promotion_items`

- Kolom · `id uuid`, `promotion_id uuid`, `target_type character varying(32)`, `target_id uuid`, `discount_amount numeric(15,2)`, `discount_type character varying(16)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (promotion_id) REFERENCES promotions(id) ON DELETE CASCADE`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `member_tier_discounts`

- Kolom · `id uuid`, `company_id uuid`, `membership_tier character varying(32)`, `target_type character varying(32)`, `discount_type character varying(16)`, `discount_value numeric(15,2)`, `min_spend numeric(15,2)`, `is_active boolean`, `timestamps`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `online_stock_allocations`

- Kolom · `id uuid`, `warehouse_id uuid`, `product_id uuid`, `allocated_qty integer`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`, `FOREIGN KEY (warehouse_id) REFERENCES warehouses(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (warehouse_id, product_id)`.
- Indeks unik · `btree (id)`, `btree (warehouse_id, product_id)`.
- Jumlah indeks · 3.

### `online_orders`

- Kolom · `id uuid`, `company_id uuid`, `order_number character varying(64)`, `customer_name character varying(255)`, `customer_phone character varying(64)`, `grand_total numeric(15,2)`, `payment_status character varying(32)`, `fulfillment_status character varying(32)`, `tracking_number? character varying(128)`, `created_at? timestamp(6) without time zone`, `updated_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Constraint unik · `UNIQUE (order_number)`.
- Indeks unik · `btree (order_number)`, `btree (id)`.
- Jumlah indeks · 3.

### `online_order_items`

- Kolom · `id uuid`, `online_order_id uuid`, `product_id uuid`, `product_name character varying(255)`, `qty integer`, `unit_price numeric(15,2)`, `subtotal numeric(15,2)`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (online_order_id) REFERENCES online_orders(id) ON DELETE CASCADE`, `FOREIGN KEY (product_id) REFERENCES products(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `cms_contents`

- Kolom · `id uuid`, `company_id uuid`, `content_type character varying(32)`, `title character varying(255)`, `slug character varying(255)`, `summary? text`, `body? text`, `image_url? text`, `sort_order integer`, `is_published boolean`, `timestamps`.
- Kunci utama · `PRIMARY KEY (id)`.
- Relasi FK · `FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE RESTRICT`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

## Tabel framework

### `migrations`

- Kolom · `id integer`, `migration character varying(255)`, `batch integer`.
- Kunci utama · `PRIMARY KEY (id)`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 1.

### `sessions`

- Kolom · `id character varying(255)`, `user_id? uuid`, `ip_address? character varying(45)`, `user_agent? text`, `payload text`, `last_activity timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 3.

### `cache`

- Kolom · `key character varying(255)`, `value text`, `expiration timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (key)`.
- Indeks unik · `btree (key)`.
- Jumlah indeks · 2.

### `cache_locks`

- Kolom · `key character varying(255)`, `owner character varying(255)`, `expiration timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (key)`.
- Indeks unik · `btree (key)`.
- Jumlah indeks · 2.

### `jobs`

- Kolom · `id bigint`, `queue character varying(255)`, `payload text`, `attempts integer`, `reserved_at? timestamp(6) without time zone`, `available_at timestamp(6) without time zone`, `created_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 2.

### `failed_jobs`

- Kolom · `id bigint`, `job_id character varying(36)`, `connection character varying(255)`, `queue character varying(255)`, `payload text`, `error text`, `failed_at timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Constraint unik · `UNIQUE (job_id)`.
- Indeks unik · `btree (job_id)`, `btree (id)`.
- Jumlah indeks · 3.

### `job_batches`

- Kolom · `id character varying(36)`, `name? character varying(255)`, `total_jobs integer`, `pending_jobs integer`, `failed_jobs integer`, `options text`, `created_at timestamp(6) without time zone`, `cancelled_at? timestamp(6) without time zone`, `finished_at? timestamp(6) without time zone`.
- Kunci utama · `PRIMARY KEY (id)`.
- Indeks unik · `btree (id)`.
- Jumlah indeks · 1.

### `job_batch_jobs`

- Kolom · `batch_id character varying(36)`, `job_id character varying(36)`, `status character varying(16)`.
- Kunci utama · `PRIMARY KEY (batch_id, job_id)`.
- Indeks unik · `btree (batch_id, job_id)`.
- Jumlah indeks · 1.

