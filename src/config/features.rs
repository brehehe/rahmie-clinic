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
    /// D06–D09 — evaluate active member pricing rules on standalone checkout.
    #[env("FEATURE_MEMBER_DISCOUNTS", default = false)]
    pub member_discounts: bool,

    /// D11–D13 — credit a referral reward to the referring patient when an invoice is paid.
    /// Blocked until reward rate, cap, and clawback rules are approved.
    #[env("FEATURE_REFERRAL_REWARD", default = false)]
    pub referral_reward: bool,
    #[env("REFERRAL_REWARD_PERCENT", default = "0")]
    pub referral_reward_percent: String,
    #[env("REFERRAL_REWARD_MAX_PER_INVOICE", default = "0")]
    pub referral_reward_max_per_invoice: String,
    #[env("FEATURE_REFERRAL_REWARD_CLAWBACK", default = false)]
    pub referral_reward_clawback: bool,

    /// D12 — permit the owner of a reward balance to settle part of their invoice.
    #[env("FEATURE_MEMBER_REWARD_REDEEM", default = false)]
    pub member_reward_redeem: bool,
    #[env("MEMBER_REWARD_MAX_PERCENT", default = "0")]
    pub member_reward_max_percent: String,
}
