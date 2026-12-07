use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::clinical::{RegisterVisitInput, register_visit};
use crate::actions::rbac::{user_has_branch_access, user_has_permission};
use crate::actions::registrations::{
    CreateBookingInput, add_adhoc_duty_session, call_patient_visit, cancel_booking_appointment,
    checkin_booking_appointment, create_booking_appointment, get_queue_display_data, list_bookings_data,
    list_registrations_data,
};
use crate::models::{Appointment, Branch, User, Visit};

#[laravel::query]
pub struct RegistrationFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateRegistrationInput {
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    pub new_patient_gender: Option<String>,
    #[validate(required)]
    pub purpose: String,
    pub poli_name: Option<String>,
    #[validate(required)]
    pub source: String,
    pub consultant_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddDutySessionInput {
    #[validate(required)]
    pub doctor_id: Uuid,
    #[validate(required)]
    pub poli_name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBookingForm {
    pub patient_id: Option<Uuid>,
    pub new_patient_name: Option<String>,
    pub new_patient_phone: Option<String>,
    #[validate(required)]
    pub purpose: String,
    #[validate(required)]
    pub source: String,
    pub consultant_id: Option<Uuid>,
    #[validate(required)]
    pub scheduled_at: String,
    pub notes: Option<String>,
}

fn active_branch_for_user(session: &Session, user: &User) -> Option<Uuid> {
    session
        .get::<String>("active_branch_id")
        .and_then(|s| s.parse::<Uuid>().ok())
        .or(user.default_branch_id)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<RegistrationFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = list_registrations_data(branch_id, filters.search.as_deref(), filters.status.as_deref()).await?;

    Ok(inertia::render(
        "registrations/Index",
        props! {
            visits => data.visits,
            patients => data.patients,
            activeDoctors => data.active_doctors,
            allDoctors => data.all_doctors,
            queueSummary => data.queue_summary,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn bookings(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<RegistrationFilters>,
) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = list_bookings_data(branch_id, filters.search.as_deref(), filters.status.as_deref()).await?;

    Ok(inertia::render(
        "registrations/Bookings",
        props! {
            bookings => data.bookings,
            patients => data.patients,
            allDoctors => data.all_doctors,
            scheduledBookingsCount => data.scheduled_bookings_count,
            branchName => data.branch_name,
            filters => props! {
                search => filters.search,
                status => filters.status,
            },
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<CreateRegistrationInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    register_visit(RegisterVisitInput {
        company_id: branch.company_id,
        branch,
        actor_id: user.id,
        patient_id: input.patient_id,
        new_patient_name: input.new_patient_name,
        new_patient_phone: input.new_patient_phone,
        new_patient_gender: input.new_patient_gender,
        purpose: input.purpose,
        poli_name: input.poli_name,
        source: input.source,
        consultant_id: input.consultant_id,
        appointment_id: None,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn call(Authenticated(user): Authenticated<User>, visit: Visit) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.view").await?
        && !user_has_permission(user.id, "medical_records.view").await?
    {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, visit.branch_id).await? {
        return Err(laravel::abort(403));
    }

    call_patient_visit(visit.id, user.id).await?;
    Ok(Redirect::back())
}

pub async fn store_duty_session(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<AddDutySessionInput>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await?
        && !user_has_permission(user.id, "medical_records.view").await?
    {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    add_adhoc_duty_session(branch, input.doctor_id, input.poli_name, user.id).await?;
    Ok(Redirect::back())
}

pub async fn store_booking(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<StoreBookingForm>,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user).ok_or_else(|| laravel::abort(422))?;
    if !user_has_branch_access(user.id, branch_id).await? {
        return Err(laravel::abort(403));
    }

    let branch = Branch::query()
        .filter(Branch::id.eq(branch_id) & Branch::deleted_at.is_null())
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    create_booking_appointment(CreateBookingInput {
        branch,
        actor_id: user.id,
        patient_id: input.patient_id,
        new_patient_name: input.new_patient_name,
        new_patient_phone: input.new_patient_phone,
        purpose: input.purpose,
        source: input.source,
        consultant_id: input.consultant_id,
        scheduled_at: input.scheduled_at,
        notes: input.notes,
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn checkin_booking(
    Authenticated(user): Authenticated<User>,
    appointment: Appointment,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, appointment.branch_id).await? {
        return Err(laravel::abort(403));
    }

    checkin_booking_appointment(appointment, user.id).await?;
    Ok(Redirect::back())
}

pub async fn cancel_booking(
    Authenticated(user): Authenticated<User>,
    appointment: Appointment,
) -> laravel::Result<Redirect> {
    if !user_has_permission(user.id, "visits.create").await? {
        return Err(laravel::abort(403));
    }
    if !user_has_branch_access(user.id, appointment.branch_id).await? {
        return Err(laravel::abort(403));
    }

    cancel_booking_appointment(appointment, user.id).await?;
    Ok(Redirect::back())
}

pub async fn queue_display(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    if !user_has_permission(user.id, "visits.view").await?
        && !user_has_permission(user.id, "medical_records.view").await?
    {
        return Err(laravel::abort(403));
    }

    let branch_id = active_branch_for_user(&session, &user);
    if let Some(bid) = branch_id
        && !user_has_branch_access(user.id, bid).await?
    {
        return Err(laravel::abort(403));
    }

    let data = get_queue_display_data(branch_id).await?;

    Ok(inertia::render(
        "registrations/QueueDisplay",
        props! {
            branchName => data.branch_name,
            nowCalling => data.now_calling,
            nextWaiting => data.next_waiting,
        },
    ))
}
