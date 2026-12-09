use laravel::config::Section;

/// Feature flags for business rules that are still waiting on a documented client decision
/// (see `docs/planning/01-new/08-register-keputusan-dan-gap.md`).
///
/// Every flag defaults to `false`. Enabling a flag is a business decision, not a code change: the
/// decision must be recorded with an ID (D11, D15, …), an approver, and a date before the flag is
/// switched on. Keeping the value in the environment means the rule can be turned off again
/// without a migration.
#[derive(Debug, Clone, Section)]
pub struct Features {
    /// D11–D13 — credit a referral reward to the referring patient when an invoice is paid.
    /// Blocked until reward rate, cap, and clawback rules are approved.
    #[env("FEATURE_REFERRAL_REWARD", default = false)]
    pub referral_reward: bool,
}
