use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Branch, Company, Patient, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisitStatus {
    Registered,
    Waiting,
    InExamination,
    Examined,
    InTreatment,
    Completed,
    Cancelled,
}

impl VisitStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Registered => "registered",
            Self::Waiting => "waiting",
            Self::InExamination => "in_examination",
            Self::Examined => "examined",
            Self::InTreatment => "in_treatment",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Registered, Self::Waiting | Self::Cancelled)
                | (Self::Waiting, Self::InExamination | Self::Cancelled)
                | (
                    Self::InExamination,
                    Self::Examined | Self::InTreatment | Self::Cancelled
                )
                | (Self::Examined, Self::InTreatment | Self::Completed)
                | (Self::InTreatment, Self::Completed)
        )
    }
}

#[model]
pub struct Appointment {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub patient_id: Uuid,
    pub consultant_id: Option<Uuid>,
    pub purpose: String,
    #[default]
    pub source: String,
    pub scheduled_at: Timestamp,
    #[default]
    pub status: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub branch: BelongsTo<Branch>,
    #[belongs_to]
    pub patient: BelongsTo<Patient>,
}

#[model]
pub struct Visit {
    pub id: Uuid,
    pub company_id: Uuid,
    pub branch_id: Uuid,
    pub patient_id: Uuid,
    pub appointment_id: Option<Uuid>,
    pub visit_number: String,
    pub purpose: String,
    pub poli_name: Option<String>,
    #[default]
    pub source: String,
    pub consultant_id: Option<Uuid>,
    pub queue_number: i32,
    #[default]
    pub status: String,
    pub registered_by: Option<Uuid>,
    pub checked_in_at: Timestamp,
    pub business_date: Option<Date>,
    pub called_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub company: BelongsTo<Company>,
    #[belongs_to]
    pub branch: BelongsTo<Branch>,
    #[belongs_to]
    pub patient: BelongsTo<Patient>,
    #[belongs_to]
    pub consultant: BelongsTo<Option<User>>,
}

#[model]
pub struct DoctorSchedule {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub doctor_id: Uuid,
    pub poli_name: String,
    pub day_of_week: i32,
    pub start_time: String,
    pub end_time: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub branch: BelongsTo<Branch>,
    #[belongs_to]
    pub doctor: BelongsTo<User>,
}

#[model]
pub struct DoctorDutySession {
    pub id: Uuid,
    pub branch_id: Uuid,
    pub doctor_id: Uuid,
    pub poli_name: String,
    pub duty_date: Date,
    #[default]
    pub session_type: String,
    #[default]
    pub status: String,
    pub created_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub branch: BelongsTo<Branch>,
    #[belongs_to]
    pub doctor: BelongsTo<User>,
}
