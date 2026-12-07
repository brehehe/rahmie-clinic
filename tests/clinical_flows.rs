use app::models::VisitStatus;
use laravel::testing::MakesHttpRequests;

#[test]
fn visit_status_enforces_valid_clinical_transitions() {
    assert!(VisitStatus::Registered.can_transition_to(VisitStatus::Waiting));
    assert!(VisitStatus::Waiting.can_transition_to(VisitStatus::InExamination));
    assert!(VisitStatus::InExamination.can_transition_to(VisitStatus::Examined));
    assert!(VisitStatus::Examined.can_transition_to(VisitStatus::Completed));

    assert!(!VisitStatus::Completed.can_transition_to(VisitStatus::Waiting));
    assert!(!VisitStatus::Cancelled.can_transition_to(VisitStatus::InExamination));
}

#[laravel::test]
async fn guests_cannot_access_clinical_or_patient_routes() {
    let app = app::create();

    app.get("/patients").await.assert_redirect();
    app.get("/registrations").await.assert_redirect();
    app.get("/clinical/queue").await.assert_redirect();
    app.get("/treatments/orders").await.assert_redirect();
}
