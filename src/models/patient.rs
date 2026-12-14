use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Branch, Company};

#[model]
pub struct Membership {
    pub id: Uuid,
    pub company_id: Uuid,
    pub code: String,
    pub name: String,
    #[default]
    pub discount_percent: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Patient {
    pub id: Uuid,
    pub company_id: Uuid,
    pub origin_branch_id: Uuid,
    pub patient_code: String,
    pub name: String,
    pub birth_date: Option<Date>,
    pub gender: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub membership_id: Option<Uuid>,
    #[default]
    pub member_position: String,
    pub referred_by_patient_id: Option<Uuid>,
    #[default]
    pub reward_balance: Decimal,
    pub guardian_name: Option<String>,
    pub guardian_phone: Option<String>,
    pub marital_status: Option<String>,
    pub nik: Option<String>,
    pub address: Option<String>,
    pub last_visit_at: Option<Timestamp>,
    #[default]
    pub total_visits: i32,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub origin_branch: BelongsTo<Branch>,
    #[belongs_to]
    pub membership: BelongsTo<Option<Membership>>,
}

#[factory(Patient)]
pub struct PatientFactory;

impl PatientFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Patient> {
        create!(Patient {
            company_id: laravel::str::uuid7(),
            origin_branch_id: laravel::str::uuid7(),
            patient_code: format!("PL-01{:06}", fake.unique().number(1000..999999)),
            name: fake.name(),
            gender: Some("Perempuan".to_string()),
            phone: Some(format!("0812{:08}", fake.number(10000000..99999999))),
        })
    }
}

#[model]
pub struct PatientAllergy {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub allergen: String,
    #[default]
    pub severity: String,
    pub notes: Option<String>,
    pub recorded_by: Option<Uuid>,
    pub created_at: Timestamp,
}

#[model(table = "member_reward_ledger")]
pub struct MemberRewardLedger {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub source_invoice_id: Option<Uuid>,
    pub source_payment_id: Option<Uuid>,
    pub source_refund_id: Option<Uuid>,
    pub entry_type: String,
    pub amount: Decimal,
    pub balance_after: Decimal,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
    pub created_at: Timestamp,
}
