use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::patients::{
    CreatePatientParams, create_patient, list_patients_data, list_rewards_data, update_patient_membership,
};
use crate::actions::rbac::{require_branch_access, require_permission, user_has_permission};
use crate::models::{Branch, Patient, User};

#[laravel::query]
pub struct PatientFilters {
    pub search: Option<String>,
    pub position: Option<String>,
    pub entry_type: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreatePatientInput {
    #[validate(
        required.message("Nama pasien wajib diisi."),
        max_length(255).message("Nama pasien maksimal 255 karakter.")
    )]
    pub name: String,
    pub birth_date: Option<String>,
    #[validate(max_length(64))]
    pub phone: Option<String>,
    #[validate(max_length(16))]
    pub gender: Option<String>,
    #[validate(max_length(32))]
    pub marital_status: Option<String>,
    #[validate(max_length(32))]
    pub nik: Option<String>,
    pub address: Option<String>,
    #[validate(max_length(255))]
    pub guardian_name: Option<String>,
    #[validate(max_length(255))]
    pub email: Option<String>,
    pub member_position: Option<String>,
    pub referred_by_patient_id: Option<Uuid>,
    pub visit_purpose: Option<String>,
    pub consultant_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMembershipInput {
    #[validate(required, max_length(32))]
    pub member_position: String,
    pub referred_by_patient_id: Option<Uuid>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PatientFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "patients.view").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_patients_data(company_id, filters.search.as_deref(), filters.position.as_deref()).await?;

    Ok(inertia::render(
        "patients/Index",
        props! {
            patients => data.patients,
            consultants => data.consultants,
            summary => data.summary,
            filters => props! {
                search => filters.search,
                position => filters.position,
            },
        },
    ))
}

pub async fn membership(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PatientFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "patients.view").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_patients_data(company_id, filters.search.as_deref(), filters.position.as_deref()).await?;

    Ok(inertia::render(
        "patients/Membership",
        props! {
            patients => data.patients,
            summary => data.summary,
            filters => props! {
                search => filters.search,
                position => filters.position,
            },
        },
    ))
}

pub async fn rewards(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PatientFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "patients.view").await? {
        return Err(laravel::abort(403));
    }

    let company_id = user.company_id.ok_or_else(|| laravel::abort(403))?;
    let data = list_rewards_data(company_id, filters.search.as_deref(), filters.entry_type.as_deref()).await?;
    let reward_policy = crate::actions::patients::referral_reward_policy()
        .map(|(rate, cap)| serde_json::json!({ "percent": rate.to_string(), "maxPerInvoice": cap.to_string() }));

    Ok(inertia::render(
        "patients/Rewards",
        props! {
            members => data.members,
            rewardLedger => data.reward_ledger,
            rewardPolicy => reward_policy,
            redemptionPercent => crate::actions::patients::member_reward_redemption_percent().map(|percent| percent.to_string()),
            summary => data.summary,
            filters => props! {
                search => filters.search,
                entryType => filters.entry_type,
            },
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CreatePatientInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "patients.create").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
        .ok_or_else(|| laravel::abort(422))?;

    require_branch_access(user.id, branch_id).await?;
    if input
        .visit_purpose
        .as_deref()
        .is_some_and(|purpose| !purpose.trim().is_empty())
    {
        require_permission(user.id, "visits.create").await?;
    }

    if input.name.trim().chars().count() < 3 {
        return Err(laravel::abort_with(422, "Nama sesuai KTP minimal 3 karakter."));
    }
    if input.birth_date.as_deref().map(str::trim).is_none_or(str::is_empty) {
        return Err(laravel::abort_with(422, "Tanggal lahir wajib diisi."));
    }
    if input.gender.as_deref().map(str::trim).is_none_or(str::is_empty) {
        return Err(laravel::abort_with(422, "Jenis kelamin wajib dipilih."));
    }
    if input.nik.as_deref().map(str::trim).is_none_or(str::is_empty) {
        return Err(laravel::abort_with(422, "No. KTP (NIK) 16 digit wajib diisi."));
    }
    if input.phone.as_deref().map(str::trim).is_none_or(str::is_empty) {
        return Err(laravel::abort_with(422, "Nomor telepon HP wajib diisi."));
    }
    if input.address.as_deref().map(str::trim).is_none_or(|s| s.chars().count() < 5) {
        return Err(laravel::abort_with(422, "Alamat lengkap wajib diisi (minimal 5 karakter)."));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    create_patient(CreatePatientParams {
        branch,
        actor_id: user.id,
        name: input.name,
        birth_date: input.birth_date,
        phone: input.phone,
        gender: input.gender,
        marital_status: input.marital_status,
        nik: input.nik,
        address: input.address,
        guardian_name: input.guardian_name,
        email: input.email,
        member_position: input.member_position,
        referred_by_patient_id: input.referred_by_patient_id,
        visit_purpose: input.visit_purpose,
        consultant_id: input.consultant_id,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn update_membership(
    Authenticated(user): Authenticated<User>,
    patient: Patient,
    Valid(input): Valid<UpdateMembershipInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "patients.create").await?
        && !user_has_permission(user.id, "patients.update").await?
    {
        return Err(laravel::abort(403));
    }

    if user.company_id != Some(patient.company_id) || patient.deleted_at.is_some() {
        return Err(laravel::abort(404));
    }

    update_patient_membership(patient, input.member_position, input.referred_by_patient_id, user.id).await?;

    Ok(Redirect::back())
}
