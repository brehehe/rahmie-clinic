/// Payment methods that represent money physically received at the counter.
///
/// Deposit redemption is excluded on purpose: it settles a liability, so counting it as cash
/// receipt would double-count revenue (the money was already collected at top-up).
pub const CASH_DRAWER_METHODS: &[&str] = &["cash", "qris", "transfer", "card"];

/// Reserved summary label for deposit top-ups. The payment itself keeps its real cash method; the
/// daily summary uses this label so revenue queries can exclude it.
pub const DEPOSIT_TOPUP_METHOD: &str = "deposit_topup";

/// A non-cash settlement funded by the member's existing reward balance.
pub const MEMBER_REWARD_METHOD: &str = "reward";
